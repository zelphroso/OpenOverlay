// SPDX-License-Identifier: Apache-2.0
// QtDBus client for org.freedesktop.portal.GlobalShortcuts. See portal.rs.
//
// The conversation: register our app ID, CreateSession, wait for its Response signal, BindShortcuts,
// wait for its Response signal, then listen for Activated. Nothing here blocks
// except the version check in configure(), which only runs on request.
#include "portal.h"

#include <QtDBus/QDBusArgument>
#include <QtDBus/QDBusConnection>
#include <QtDBus/QDBusMessage>
#include <QtDBus/QDBusMetaType>
#include <QtDBus/QDBusPendingCallWatcher>
#include <QtDBus/QDBusPendingReply>
#include <QtDBus/QDBusVariant>

namespace {

const QString kService = QStringLiteral("org.freedesktop.portal.Desktop");
const QString kPath = QStringLiteral("/org/freedesktop/portal/desktop");
const QString kInterface = QStringLiteral("org.freedesktop.portal.GlobalShortcuts");
const QString kRequestInterface = QStringLiteral("org.freedesktop.portal.Request");

// A fixed session token. The KDE portal files shortcuts under this token when
// it cannot tell which app is calling (no installed .desktop file), so a fixed
// one keeps the user's key choices across restarts.
const QString kSessionToken = QStringLiteral("openoverlay");
const QString kCreateToken = QStringLiteral("openoverlay_create");
const QString kBindToken = QStringLiteral("openoverlay_bind");

// One entry of the portal's a(sa{sv}) shortcut list.
struct PortalShortcut {
    QString id;
    QVariantMap properties;
};

QDBusArgument &operator<<(QDBusArgument &argument, const PortalShortcut &shortcut)
{
    argument.beginStructure();
    argument << shortcut.id << shortcut.properties;
    argument.endStructure();
    return argument;
}

const QDBusArgument &operator>>(const QDBusArgument &argument, PortalShortcut &shortcut)
{
    argument.beginStructure();
    argument >> shortcut.id >> shortcut.properties;
    argument.endStructure();
    return argument;
}

QString fromRust(rust::Str text)
{
    return QString::fromUtf8(text.data(), static_cast<qsizetype>(text.size()));
}

openoverlay::ShortcutPortal *g_portal = nullptr;

} // namespace

Q_DECLARE_METATYPE(PortalShortcut)

namespace openoverlay {

void portal_bind(rust::Str app_id, rust::Str toggle_id, rust::Str toggle_trigger, rust::Str panic_id, rust::Str panic_trigger,
                 EventCallback on_event)
{
    if (g_portal) {
        return;
    }
    g_portal = new ShortcutPortal(
        fromRust(app_id),
        {
            {fromRust(toggle_id), QStringLiteral("Open or close the overlay"), fromRust(toggle_trigger)},
            {fromRust(panic_id), QStringLiteral("Panic: hide everything and release input"), fromRust(panic_trigger)},
        },
        on_event);
    g_portal->start();
}

bool portal_configure()
{
    return g_portal && g_portal->configure();
}

ShortcutPortal::ShortcutPortal(QString app_id, QList<Shortcut> shortcuts, EventCallback on_event)
    : m_appId(std::move(app_id))
    , m_shortcuts(std::move(shortcuts))
    , m_onEvent(on_event)
{
    qDBusRegisterMetaType<PortalShortcut>();
    qDBusRegisterMetaType<QList<PortalShortcut>>();
}

void ShortcutPortal::report(const char *kind, const QString &detail)
{
    const QByteArray utf8 = detail.toUtf8();
    m_onEvent(rust::Str(kind), rust::Str(utf8.constData(), static_cast<size_t>(utf8.size())));
}

// Where the portal will emit the Response for a request made with this token:
// the caller's bus name without the leading ':' and with '.' turned into '_'.
QString ShortcutPortal::requestPath(const QString &token) const
{
    QString sender = QDBusConnection::sessionBus().baseService().mid(1);
    sender.replace(QLatin1Char('.'), QLatin1Char('_'));
    return kPath + QStringLiteral("/request/") + sender + QLatin1Char('/') + token;
}

// Subscribe before calling, so a fast Response cannot be missed.
bool ShortcutPortal::watchRequest(const QString &token, const char *slot)
{
    return QDBusConnection::sessionBus().connect(kService, requestPath(token), kRequestInterface,
                                                 QStringLiteral("Response"), this, slot);
}

void ShortcutPortal::start()
{
    QDBusConnection bus = QDBusConnection::sessionBus();
    if (!bus.isConnected()) {
        report("unavailable", QStringLiteral("no session D-Bus"));
        return;
    }

    // Tell the portal which app this connection belongs to. Unsandboxed apps
    // are otherwise anonymous, and the portal refuses shortcuts to those. The
    // ID only counts if a .desktop file of that name is installed.
    //
    // Errors are expected and ignored: older portals have no registry, and Qt
    // may already have registered the same ID. What matters is whether
    // CreateSession is then accepted.
    QDBusMessage call = QDBusMessage::createMethodCall(kService, kPath, QStringLiteral("org.freedesktop.host.portal.Registry"),
                                                       QStringLiteral("Register"));
    call << m_appId << QVariantMap();
    auto *watcher = new QDBusPendingCallWatcher(bus.asyncCall(call), this);
    connect(watcher, &QDBusPendingCallWatcher::finished, this, [this](QDBusPendingCallWatcher *finished) {
        finished->deleteLater();
        createSession();
    });
}

void ShortcutPortal::createSession()
{
    QDBusConnection bus = QDBusConnection::sessionBus();
    if (!watchRequest(kCreateToken, SLOT(onSessionCreated(uint, QVariantMap)))) {
        report("unavailable", QStringLiteral("could not listen for the portal's answer"));
        return;
    }

    QDBusMessage call = QDBusMessage::createMethodCall(kService, kPath, kInterface, QStringLiteral("CreateSession"));
    call << QVariantMap{
        {QStringLiteral("handle_token"), kCreateToken},
        {QStringLiteral("session_handle_token"), kSessionToken},
    };
    auto *watcher = new QDBusPendingCallWatcher(bus.asyncCall(call), this);
    connect(watcher, &QDBusPendingCallWatcher::finished, this, [this](QDBusPendingCallWatcher *finished) {
        finished->deleteLater();
        const QDBusPendingReply<QDBusObjectPath> reply = *finished;
        if (!reply.isError()) {
            return;
        }
        if (reply.error().message().contains(QLatin1String("app id"), Qt::CaseInsensitive)) {
            report("unavailable", QStringLiteral("the desktop portal does not know this app; install %1.desktop "
                                                 "into ~/.local/share/applications (install.sh does this)").arg(m_appId));
        } else {
            report("unavailable", QStringLiteral("the desktop portal has no GlobalShortcuts (%1)").arg(reply.error().message()));
        }
    });
}

void ShortcutPortal::onSessionCreated(uint response, const QVariantMap &results)
{
    if (response != 0) {
        report("unavailable", QStringLiteral("the portal refused a shortcut session (code %1)").arg(response));
        return;
    }
    // The portal sends the session handle as a plain string here.
    m_session = results.value(QStringLiteral("session_handle")).toString();
    if (m_session.isEmpty()) {
        report("unavailable", QStringLiteral("the portal returned no session"));
        return;
    }

    QDBusConnection bus = QDBusConnection::sessionBus();
    bus.connect(kService, kPath, kInterface, QStringLiteral("Activated"), this,
                SLOT(onActivated(QDBusObjectPath, QString, qulonglong, QVariantMap)));
    watchRequest(kBindToken, SLOT(onShortcutsBound(uint, QVariantMap)));

    QList<PortalShortcut> wanted;
    for (const Shortcut &shortcut : std::as_const(m_shortcuts)) {
        wanted.append({shortcut.id,
                       {
                           {QStringLiteral("description"), shortcut.description},
                           {QStringLiteral("preferred_trigger"), shortcut.trigger},
                       }});
    }

    QDBusMessage call = QDBusMessage::createMethodCall(kService, kPath, kInterface, QStringLiteral("BindShortcuts"));
    call << QVariant::fromValue(QDBusObjectPath(m_session)) << QVariant::fromValue(wanted)
         << QString() // parent window: none, the overlay is not open at this point
         << QVariantMap{{QStringLiteral("handle_token"), kBindToken}};
    auto *watcher = new QDBusPendingCallWatcher(bus.asyncCall(call), this);
    connect(watcher, &QDBusPendingCallWatcher::finished, this, [this](QDBusPendingCallWatcher *finished) {
        finished->deleteLater();
        const QDBusPendingReply<QDBusObjectPath> reply = *finished;
        if (reply.isError()) {
            report("unavailable", QStringLiteral("binding failed (%1)").arg(reply.error().message()));
        }
    });
}

void ShortcutPortal::onShortcutsBound(uint response, const QVariantMap &results)
{
    if (response == 1) {
        report("unavailable", QStringLiteral("you declined the shortcuts in the desktop's dialog"));
        return;
    }
    if (response != 0) {
        report("unavailable", QStringLiteral("the portal could not bind the shortcuts (code %1)").arg(response));
        return;
    }
    // Report what the desktop actually bound, which may differ from what we asked for.
    QStringList bound;
    const auto shortcuts = qdbus_cast<QList<PortalShortcut>>(results.value(QStringLiteral("shortcuts")));
    for (const PortalShortcut &shortcut : shortcuts) {
        const QString trigger = shortcut.properties.value(QStringLiteral("trigger_description")).toString();
        bound.append(QStringLiteral("%1 = %2").arg(shortcut.id, trigger.isEmpty() ? QStringLiteral("(no key set)") : trigger));
    }
    report("bound", bound.isEmpty() ? QStringLiteral("(the portal listed none)") : bound.join(QStringLiteral(", ")));
}

void ShortcutPortal::onActivated(const QDBusObjectPath &session, const QString &shortcutId, qulonglong, const QVariantMap &)
{
    if (session.path() == m_session) {
        report("activated", shortcutId);
    }
}

bool ShortcutPortal::configure()
{
    if (m_session.isEmpty()) {
        return false;
    }
    QDBusConnection bus = QDBusConnection::sessionBus();

    // ConfigureShortcuts was added in version 2 of the portal interface.
    QDBusMessage get = QDBusMessage::createMethodCall(kService, kPath, QStringLiteral("org.freedesktop.DBus.Properties"),
                                                      QStringLiteral("Get"));
    get << kInterface << QStringLiteral("version");
    const QDBusPendingReply<QDBusVariant> version = bus.call(get, QDBus::Block, 1000);
    if (version.isError() || version.value().variant().toUInt() < 2) {
        return false;
    }

    QDBusMessage call = QDBusMessage::createMethodCall(kService, kPath, kInterface, QStringLiteral("ConfigureShortcuts"));
    call << QVariant::fromValue(QDBusObjectPath(m_session)) << QString() << QVariantMap();
    bus.asyncCall(call);
    return true;
}

} // namespace openoverlay
