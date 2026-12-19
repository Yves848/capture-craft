// La barre du banc : la zone de notification de Quickshell, celle de la barre d'Omarchy, et le
// menu de chaque icône en lignes cliquables. Elle réserve le haut de l'écran, comme l'autre.
import QtQuick
import Quickshell
import Quickshell.Services.SystemTray

ShellRoot {
  PanelWindow {
    id: barre
    screen: Quickshell.screens.find(s => s.name === "WAYLAND-1")
    anchors { top: true; left: true; right: true }
    implicitHeight: 30
    color: "#205080"
    Row {
      Repeater {
        model: SystemTray.items
        Image {
          required property var modelData
          width: 30; height: 30
          source: modelData.icon
          MouseArea {
            anchors.fill: parent
            onClicked: {
              console.log("ICONE", parent.modelData.id, parent.modelData.onlyMenu, parent.modelData.tooltipTitle)
              ouvreur.menu = parent.modelData.menu
              menu.visible = !menu.visible
            }
          }
        }
      }
    }
  }
  QsMenuOpener { id: ouvreur }
  PopupWindow {
    id: menu
    anchor.window: barre
    anchor.rect.y: 30
    implicitWidth: 420
    implicitHeight: 600
    color: "#e0e0e0"
    Column {
      Repeater {
        model: ouvreur.children
        Rectangle {
          required property var modelData
          required property int index
          width: 420; height: modelData.isSeparator ? 6 : 24
          color: modelData.isSeparator ? "#808080" : "#f4f4f4"
          Text { text: parent.modelData.text; color: parent.modelData.enabled ? "black" : "gray" }
          Component.onCompleted: console.log("LIGNE", index, y, modelData.isSeparator, modelData.hasChildren, modelData.text)
          MouseArea {
            anchors.fill: parent
            onClicked: { menu.visible = false; parent.modelData.triggered() }
          }
        }
      }
    }
  }
}
