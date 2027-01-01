// SPDX-License-Identifier: Apache-2.0
// QtDBus client for org.freedesktop.portal.GlobalShortcuts. See portal.rs.
#pragma once

#include <QtCore/QObject>
#include <QtCore/QString>
#include <QtCore/QVariantMap>
#include <QtDBus/QDBusObjectPath>

#include "rust/cxx.h"

namespace openoverlay {

using EventCallback = rust::Fn<void(rust::Str kind, rust::Str detail)>;

void portal_bind(rust::Str app_id, rust::Str toggle_id, rust::Str toggle_trigger, rust::Str panic_id, rust::Str panic_trigger,
                 EventCallback on_event);
bool portal_configure();

class ShortcutPortal : public QObject
{
    Q_OBJECT
public:
    struct Shortcut {
        QString id;
        QString description;
        QString trigger;
    };

    ShortcutPortal(QString app_id, QList<Shortcut> shortcuts, EventCallback on_event);
    void start();
    bool configure();

private Q_SLOTS:
    void onSessionCreated(uint response, const QVariantMap &results);
    void onShortcutsBound(uint response, const QVariantMap &results);
    void onActivated(const QDBusObjectPath &session, const QString &shortcutId, qulonglong timestamp,
                     const QVariantMap &options);

private:
    void createSession();
    QString requestPath(const QString &token) const;
    bool watchRequest(const QString &token, const char *slot);
    void report(const char *kind, const QString &detail);

    QString m_appId;
    QList<Shortcut> m_shortcuts;
    EventCallback m_onEvent;
    QString m_session;
};

} // namespace openoverlay
