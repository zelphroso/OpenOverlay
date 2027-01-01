// The overlay surface: one transparent, fullscreen layer-shell window on the
// compositor's overlay layer, which sits above fullscreen apps.
import QtQuick
import QtQuick.Window
import org.kde.layershell as LayerShell
import org.openoverlay

Window {
    id: root

    // Rust owns whether the overlay is open. Hiding the window unmaps the
    // surface, so nothing is drawn and no input is held while closed.
    visible: overlay.open
    color: "transparent"
    flags: Qt.FramelessWindowHint

    LayerShell.Window.scope: "openoverlay"
    LayerShell.Window.layer: LayerShell.Window.LayerOverlay
    LayerShell.Window.anchors: LayerShell.Window.AnchorTop | LayerShell.Window.AnchorBottom
                               | LayerShell.Window.AnchorLeft | LayerShell.Window.AnchorRight
    // -1: cover panels too, and do not push other windows aside.
    LayerShell.Window.exclusionZone: -1
    // Exclusive keyboard focus is what moves input away from the app below.
    // The pointer follows, because the surface covers the whole screen.
    LayerShell.Window.keyboardInteractivity: LayerShell.Window.KeyboardInteractivityExclusive

    Component.onCompleted: {
        // Open on the screen in use, not always the first one. The property
        // arrived in LayerShellQt 6.6; older versions keep the default screen.
        if (LayerShell.Window.wantsToBeOnActiveScreen !== undefined)
            LayerShell.Window.wantsToBeOnActiveScreen = true
    }

    Overlay {
        id: overlay
        onQuitRequested: Qt.quit()
    }

    Item {
        anchors.fill: parent
        focus: true
        Keys.onEscapePressed: overlay.close()

        // A faint wash so it is plain the overlay is open.
        Rectangle {
            anchors.fill: parent
            color: "#000000"
            opacity: 0.2
        }

        // An explicit arrow cursor over the whole surface: this is what the
        // user sees in place of a cursor the app below had hidden or locked.
        MouseArea {
            anchors.fill: parent
            cursorShape: Qt.ArrowCursor
            acceptedButtons: Qt.NoButton
            hoverEnabled: true
            onPositionChanged: mouse => pointer.text = "Pointer: " + Math.round(mouse.x) + ", " + Math.round(mouse.y)
        }

        Text {
            anchors.horizontalCenter: parent.horizontalCenter
            anchors.top: parent.top
            anchors.topMargin: 24
            text: "OpenOverlay"
            color: "white"
            opacity: 0.5
            font.pixelSize: 28
            font.bold: true
        }

        // Milestone 1 test card. It goes away when real widgets arrive.
        Rectangle {
            anchors.centerIn: parent
            width: column.implicitWidth + 48
            height: column.implicitHeight + 36
            radius: 12
            color: "#cc10151c"
            border.color: "#40ffffff"

            Column {
                id: column
                anchors.centerIn: parent
                spacing: 8

                Text {
                    text: "The overlay is open"
                    color: "white"
                    font.pixelSize: 20
                    font.bold: true
                }
                Text {
                    text: "Move the mouse: the numbers below should follow it."
                    color: "#d0ffffff"
                    font.pixelSize: 14
                }
                Text {
                    id: pointer
                    text: "Pointer: not seen yet"
                    color: "#6BB8F0"
                    font.pixelSize: 14
                }
                Text {
                    text: "Esc or the toggle shortcut closes. The panic shortcut hides everything."
                    color: "#d0ffffff"
                    font.pixelSize: 14
                }
            }
        }
    }
}
