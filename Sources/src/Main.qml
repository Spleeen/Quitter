// Quitter - shared Qt Quick front end.
// Date: 01/01/2027
import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Layouts
import QtQuick.Dialogs
import Qt.labs.platform as Native
import quitter

ApplicationWindow {
    id: win
    function send(data) {
        return JSON.parse(Backend.exchange(JSON.stringify(data)));
    }
    property var cfg: send({
        op: "load"
    })
    property bool en: cfg.en
    function trf(fr, eng) {
        return en ? eng : fr;
    }
    property int mode: settings.visible ? theme.currentIndex : cfg.theme
    readonly property bool night: mode === 2 || (mode === 0 && Qt.styleHints.colorScheme === Qt.Dark)
    readonly property color ink: night ? "#eef3fc" : "#182337"
    readonly property color dim: night ? "#afbdd1" : "#52647b"
    readonly property color panel: night ? "#222832" : "#ffffff"
    readonly property color edge: night ? "#394454" : "#d3dce7"
    readonly property color hover: night ? "#303f51" : "#edf5ff"
    readonly property color mark: night ? "#254d72" : "#d9eaff"
    readonly property color blue: night ? "#80caff" : "#075fb1"
    readonly property bool mac: Qt.platform.os === "osx"
    property var selected: []
    property var ruleStates: ({})
    property string sortKey: "label"
    property bool ascending: true
    property int anchorIndex: -1
    property bool finishing: false
    property bool capture: cfg.preview && cfg.testArgs.indexOf("--capture") >= 0
    property var rows: filtered()
    function filtered() {
        const query = filter.text.trim().toLocaleLowerCase();
        let a = cfg.rules.filter(r => r.label.toLocaleLowerCase().includes(query));
        return a.sort((a, b) => {
            const x = a[sortKey], y = b[sortKey];
            const cmp = typeof x === "number" ? x - y : x.localeCompare(y);
            return (ascending ? 1 : -1) * cmp || a.label.localeCompare(b.label);
        });
    }
    function applyCommand(data) {
        cfg = send(data);
        selected = selected.filter(k => cfg.rules.some(r => r.key === k));
    }
    function selectRow(i, modifiers) {
        if (!rows[i])
            return;
        const key = rows[i].key;
        if ((modifiers & Qt.ShiftModifier) && anchorIndex >= 0)
            selected = rows.slice(Math.min(i, anchorIndex), Math.max(i, anchorIndex) + 1).map(r => r.key);
        else {
            anchorIndex = i;
            if (modifiers & (Qt.ControlModifier | Qt.MetaModifier))
                selected = selected.includes(key) ? selected.filter(k => k !== key) : selected.concat(key);
            else
                selected = [key];
        }
        list.currentIndex = i;
        list.forceActiveFocus();
    }
    function reveal() {
        win.showNormal();
        win.raise();
        win.requestActivate();
    }
    function actName(r) {
        return r.action === 5 ? trf("Zone de notification", "Notification area") : r.action === 2 ? (r.web ? trf("Fermer la fenêtre", "Close window") : trf("Fermer", "Close")) : trf("Réduire", "Minimize");
    }
    function choose(i, delay, source) {
        if (!selected.includes(rows[i].key))
            selectRow(i, 0);
        const r = rows[i];
        choices.ids = selected.slice();
        choices.forDelay = delay;
        const batch = rows.filter(v => selected.includes(v.key));
        let opts = [];
        if (delay) {
            let times = [1, 2, 3, 5, 10, 15, 20, 30, 45, 60, 90, 120, 180, 240];
            if (!times.includes(r.delay))
                times.push(r.delay);
            times.sort((a, b) => a - b);
            opts = times.map(n => ({
                        label: n + " min",
                        val: n,
                        checked: batch.every(v => v.delay === n)
                    }));
            opts.push({
                label: trf("Personnalisé…", "Custom…"),
                val: -1
            });
        } else {
            opts.push({
                label: trf("Réduire", "Minimize"),
                val: 0,
                checked: batch.every(v => v.action === 0)
            });
            if (batch.every(v => v.tray))
                opts.push({
                    label: trf("Zone de notification", "Notification area"),
                    val: 5,
                    checked: batch.every(v => v.action === 5)
                });
            const can = batch.every(v => v.closable);
            opts.push({
                label: can ? (r.web ? trf("Fermer la fenêtre", "Close window") : trf("Fermer", "Close")) : trf("Fermer (protégée)", "Close (protected)"),
                val: 2,
                checked: batch.every(v => v.action === 2),
                disabled: !can
            });
        }
        customValue.value = r.delay;
        choices.items = opts;
        const pos = source.mapToItem(win.contentItem, 0, source.height);
        choices.x = Math.max(8, Math.min(pos.x, win.width - choices.width - 8));
        choices.y = pos.y + choices.height < win.height ? pos.y : Math.max(6, pos.y - source.height - choices.height);
        choices.open();
    }
    width: 744
    height: Math.min(780, Screen.desktopAvailableHeight - 64)
    minimumWidth: 650
    minimumHeight: 540
    visible: !cfg.background || (tray !== null && !tray.available)
    title: cfg.preview ? trf("Quitter — Aperçu", "Quitter — Preview") : "Quitter"
    color: night ? "#171c24" : "#f2f5f9"
    font.family: mac ? ".AppleSystemUIFont" : "Segoe UI"
    font.pixelSize: 13
    palette.window: win.color
    palette.windowText: ink
    palette.base: panel
    palette.text: ink
    palette.button: panel
    palette.buttonText: ink
    palette.highlight: mark
    palette.highlightedText: ink
    palette.placeholderText: dim
    onClosing: event => {
        if (!finishing && !cfg.preview && tray && tray.available) {
            event.accepted = false;
            hide();
        }
    }
    property var tray: null
    Component.onCompleted: {
        if (!cfg.preview || cfg.testArgs.includes("--check-tray")) {
            tray = trayFactory.createObject(win);
            if (!tray || !tray.available)
                show();
            if (cfg.preview)
                trayTest.start();
        }
    }
    Timer {
        id: trayTest
        interval: 1800
        onTriggered: {
            console.info("Tray available", !!tray && tray.available, "Visible", win.visible);
            Qt.quit();
        }
    }
    Component {
        id: trayFactory
        Native.SystemTrayIcon {
            visible: true
            icon.source: cfg.logo
            tooltip: "Quitter"
            onActivated: reason => {
                if (reason === Native.SystemTrayIcon.Trigger || reason === Native.SystemTrayIcon.DoubleClick)
                    win.reveal();
            }
            menu: Native.Menu {
                Native.MenuItem {
                    text: trf("Ouvrir Quitter", "Open Quitter")
                    onTriggered: win.reveal()
                }
                Native.MenuItem {
                    text: cfg.paused ? trf("Reprendre", "Resume") : trf("Suspendre", "Pause")
                    onTriggered: applyCommand({
                        op: "pause"
                    })
                }
                Native.MenuItem {
                    text: trf("Quitter complètement", "Exit Quitter")
                    onTriggered: {
                        finishing = true;
                        Qt.quit();
                    }
                }
            }
        }
    }
    Timer {
        interval: 1000
        repeat: true
        running: !cfg.preview
        onTriggered: {
            const result = send({
                op: "tick"
            });
            if (result.reveal)
                reveal();
            if (result.changed || result.error !== cfg.error)
                applyCommand({
                    op: "load"
                });
            if (win.visible)
                win.ruleStates = result.status;
        }
    }
    component Btn: Button {
        id: b
        property bool primary: false
        property bool flatStyle: false
        property bool danger: false
        property string help: ""
        implicitHeight: 34
        implicitWidth: Math.max(34, implicitContentWidth + 26)
        padding: 6
        hoverEnabled: true
        Accessible.name: help || text
        ToolTip.visible: cfg.tips && help.length && hovered
        ToolTip.delay: 1300
        ToolTip.text: help
        background: Rectangle {
            radius: 7
            color: b.hovered && b.danger ? "#b62336" : b.primary ? (b.hovered ? "#07559d" : "#096ac6") : b.down ? mark : b.hovered ? hover : b.flatStyle ? "transparent" : panel
            border.width: b.visualFocus || (!b.flatStyle && !b.primary) ? 1 : 0
            border.color: b.visualFocus ? blue : edge
        }
        contentItem: Label {
            text: b.text
            font: b.font
            textFormat: Text.PlainText
            horizontalAlignment: Text.AlignHCenter
            verticalAlignment: Text.AlignVCenter
            color: !b.enabled ? dim : b.primary || (b.danger && b.hovered) ? "white" : b.flatStyle ? blue : ink
        }
    }
    component SearchBox: TextField {
        id: box
        Layout.fillWidth: true
        implicitHeight: 38
        leftPadding: 34
        rightPadding: 34
        topPadding: 0
        bottomPadding: 0
        verticalAlignment: Text.AlignVCenter
        placeholderText: trf("Filtrer les applications", "Filter apps")
        selectByMouse: true
        color: ink
        background: Rectangle {
            color: panel
            radius: 8
            border.color: box.activeFocus ? blue : edge
        }
        Canvas {
            anchors.left: parent.left
            anchors.leftMargin: 11
            anchors.verticalCenter: parent.verticalCenter
            width: 16
            height: 16
            property color stroke: dim
            onStrokeChanged: requestPaint()
            onPaint: {
                const c = getContext("2d");
                c.reset();
                c.strokeStyle = stroke;
                c.lineWidth = 1.5;
                c.beginPath();
                c.arc(6.7, 6.7, 5, 0, Math.PI * 2);
                c.moveTo(10.3, 10.3);
                c.lineTo(15, 15);
                c.stroke();
            }
        }
        Btn {
            visible: box.text.length > 0
            anchors.right: parent.right
            anchors.rightMargin: 4
            anchors.verticalCenter: parent.verticalCenter
            width: 28
            height: 28
            flatStyle: true
            text: "×"
            font.pixelSize: 19
            onClicked: box.clear()
            help: trf("Effacer", "Clear")
        }
    }
    component Sheet: Popup {
        anchors.centerIn: Overlay.overlay
        modal: true
        focus: true
        padding: 22
        closePolicy: Popup.CloseOnEscape
        background: Rectangle {
            color: win.color
            radius: 14
            border.color: edge
        }
        Overlay.modal: Rectangle {
            color: "#58071020"
        }
    }
    component AppIcon: Item {
        id: iconCell
        required property string appKey
        required property string name
        implicitWidth: 24
        implicitHeight: 24
        Image {
            id: img
            anchors.fill: parent
            source: iconCell.appKey ? win.send({
                op: "icon",
                id: iconCell.appKey
            }) : ""
            fillMode: Image.PreserveAspectFit
            mipmap: true
        }
        Rectangle {
            anchors.fill: parent
            visible: img.status !== Image.Ready
            radius: 6
            color: mark
            Label {
                anchors.centerIn: parent
                text: iconCell.name.slice(0, 1).toUpperCase()
                font.bold: true
                color: blue
                textFormat: Text.PlainText
            }
        }
    }
    Shortcut {
        sequences: [StandardKey.Find]
        enabled: !settings.visible && !about.visible
        onActivated: {
            const box = picker.visible ? find : filter;
            box.forceActiveFocus();
            box.selectAll();
        }
    }
    Shortcut {
        sequences: [StandardKey.Preferences]
        enabled: !settings.visible && !picker.visible
        onActivated: settings.open()
    }
    ColumnLayout {
        id: body
        anchors.fill: parent
        anchors.margins: 16
        spacing: 12
        RowLayout {
            Layout.fillWidth: true
            spacing: 7
            SearchBox {
                id: filter
                onTextChanged: {
                    selected = [];
                    anchorIndex = -1;
                }
                Keys.onEscapePressed: {
                    clear();
                    list.forceActiveFocus();
                }
            }
            Btn {
                text: "+"
                help: trf("Ajouter des applications", "Add apps")
                flatStyle: true
                font.pixelSize: 25
                Layout.preferredWidth: 36
                onClicked: picker.open()
            }
            Btn {
                text: mac ? "…" : "\ue8b7"
                font.family: mac ? win.font.family : "Segoe Fluent Icons"
                font.pixelSize: 17
                flatStyle: true
                Layout.preferredWidth: 36
                help: trf("Parcourir", "Browse")
                onClicked: files.open()
            }
            Rectangle {
                Layout.preferredWidth: 1
                Layout.preferredHeight: 20
                color: edge
            }
            Btn {
                text: mac ? (cfg.paused ? "▶" : "Ⅱ") : (cfg.paused ? "\ue768" : "\ue769")
                font.family: mac ? win.font.family : "Segoe Fluent Icons"
                font.pixelSize: 16
                flatStyle: true
                Layout.preferredWidth: 36
                help: cfg.paused ? trf("Reprendre", "Resume") : trf("Suspendre", "Pause")
                onClicked: applyCommand({
                    op: "pause"
                })
            }
            Btn {
                id: gear
                text: mac ? "⚙" : "\ue713"
                flatStyle: true
                font.family: mac ? win.font.family : "Segoe Fluent Icons"
                font.pixelSize: 18
                Layout.preferredWidth: 36
                help: trf("Paramètres", "Settings")
                onClicked: settings.open()
            }
        }
        Label {
            visible: cfg.error || cfg.paused || cfg.preview
            Layout.fillWidth: true
            wrapMode: Text.Wrap
            color: cfg.error ? "#d85454" : blue
            text: cfg.error ? trf("Échec de l’enregistrement. Règles suspendues.", "Save failed. Rules paused.") : cfg.preview ? trf("Aperçu — Aucune action sur vos fenêtres", "Preview — Window actions are disabled") : trf("Règles suspendues", "Rules paused")
        }
        Rectangle {
            id: table
            Layout.fillHeight: true
            Layout.fillWidth: true
            color: panel
            radius: 10
            border.color: edge
            clip: true
            property int delayWidth: Math.min(126, cfg.widths[0])
            property int actionWidth: Math.max(Math.min(182, cfg.widths[1]), rows.some(v => v.action === 5) ? 168 : 134)
            property int statusWidth: Math.min(149, cfg.widths[2])
            property int appWidth: width - 48 - delayWidth - actionWidth - statusWidth
            Row {
                id: headers
                x: 1
                y: 1
                Repeater {
                    model: [["label", "Application", table.appWidth], ["delay", trf("Délai", "Delay"), table.delayWidth], ["action", "Action", table.actionWidth], ["status", trf("État", "Status"), table.statusWidth]]
                    delegate: ItemDelegate {
                        required property var modelData
                        width: modelData[2]
                        height: 38
                        leftPadding: 12
                        hoverEnabled: true
                        contentItem: Label {
                            font.pixelSize: 12
                            font.weight: Font.DemiBold
                            color: dim
                            verticalAlignment: Text.AlignVCenter
                            text: modelData[1] + (sortKey === modelData[0] ? (ascending ? "  ↑" : "  ↓") : "")
                        }
                        background: Rectangle {
                            radius: 6
                            color: parent.hovered ? hover : "transparent"
                        }
                        MouseArea {
                            visible: parent.modelData[0] !== "label"
                            anchors.left: parent.left
                            width: 8
                            height: parent.height
                            cursorShape: Qt.SizeHorCursor
                            property real initial: 0
                            property real originX: 0
                            onPressed: m => {
                                initial = parent.width;
                                originX = mapToItem(table, m.x, m.y).x;
                            }
                            onPositionChanged: m => {
                                if (!pressed)
                                    return;
                                const name = parent.modelData[0] + "Width";
                                const lower = ({
                                        "delayWidth": 84,
                                        "actionWidth": 118,
                                        "statusWidth": 100
                                    })[name];
                                table[name] = Math.max(lower, Math.min(initial + originX - mapToItem(table, m.x, m.y).x, table[name] + table.appWidth - 156));
                            }
                            onReleased: win.send({
                                op: "widths",
                                widths: [table.delayWidth, table.actionWidth, table.statusWidth]
                            })
                        }
                        onClicked: {
                            ascending = sortKey === modelData[0] ? !ascending : true;
                            sortKey = modelData[0];
                            anchorIndex = -1;
                        }
                    }
                }
            }
            Rectangle {
                x: 1
                y: 39
                width: parent.width - 2
                height: 1
                color: edge
            }
            ListView {
                id: list
                anchors.fill: parent
                anchors.topMargin: 41
                anchors.leftMargin: 1
                anchors.bottomMargin: 4
                anchors.rightMargin: 1
                clip: true
                model: rows
                boundsBehavior: Flickable.StopAtBounds
                ScrollBar.vertical: ScrollBar {}
                Keys.onPressed: e => {
                    if (currentItem && (e.key === Qt.Key_F2 || e.key === Qt.Key_Menu)) {
                        choose(currentIndex, e.key === Qt.Key_F2, currentItem);
                        e.accepted = true;
                    }
                }
                Keys.onUpPressed: e => count && selectRow(Math.max(0, currentIndex - 1), e.modifiers)
                Keys.onDownPressed: e => count && selectRow(Math.min(count - 1, currentIndex + 1), e.modifiers)
                delegate: Rectangle {
                    id: row
                    required property var modelData
                    required property int index
                    width: list.width
                    height: 46
                    color: selected.includes(modelData.key) ? mark : rowHover.hovered ? hover : "transparent"
                    HoverHandler {
                        id: rowHover
                    }
                    TapHandler {
                        onTapped: point => {
                            if (point.position.x < table.appWidth || (point.position.x > table.width - 48 - table.statusWidth && point.position.x < table.width - 48))
                                win.selectRow(row.index, point.modifiers);
                        }
                    }
                    Row {
                        anchors.verticalCenter: parent.verticalCenter
                        Item {
                            width: table.appWidth
                            height: 46
                            AppIcon {
                                x: 12
                                y: 11
                                appKey: row.modelData.key
                                name: row.modelData.label
                            }
                            Label {
                                x: 46
                                width: parent.width - 52
                                height: parent.height
                                verticalAlignment: Text.AlignVCenter
                                text: row.modelData.label
                                color: ink
                                elide: Text.ElideRight
                                textFormat: Text.PlainText
                            }
                        }
                        Repeater {
                            model: 2
                            delegate: ItemDelegate {
                                required property int index
                                width: index ? table.actionWidth : table.delayWidth
                                height: 36
                                topInset: 1
                                y: 5
                                hoverEnabled: true
                                leftPadding: 12
                                rightPadding: 22
                                background: Rectangle {
                                    color: parent.hovered ? mark : "transparent"
                                    radius: 6
                                }
                                contentItem: Label {
                                    verticalAlignment: Text.AlignVCenter
                                    text: parent.index ? actName(row.modelData) : row.modelData.delay + " min"
                                    color: ink
                                    elide: Text.ElideRight
                                }
                                Label {
                                    anchors.right: parent.right
                                    anchors.rightMargin: 9
                                    anchors.verticalCenter: parent.verticalCenter
                                    text: mac ? "⌄" : "\ue70d"
                                    font.family: mac ? win.font.family : "Segoe Fluent Icons"
                                    font.pixelSize: 10
                                    color: dim
                                }
                                onClicked: win.choose(row.index, index === 0, this)
                            }
                        }
                        Label {
                            width: table.statusWidth
                            height: 46
                            leftPadding: 12
                            verticalAlignment: Text.AlignVCenter
                            color: dim
                            elide: Text.ElideRight
                            text: cfg.preview ? "—" : win.ruleStates[row.modelData.key] || row.modelData.status
                        }
                        Btn {
                            y: 7
                            width: 32
                            height: 32
                            text: "×"
                            font.pixelSize: 19
                            flatStyle: true
                            danger: true
                            help: trf("Retirer de la liste", "Remove from list")
                            onClicked: applyCommand({
                                op: "remove",
                                id: row.modelData.key
                            })
                        }
                    }
                }
                Label {
                    anchors.centerIn: parent
                    visible: !list.count
                    color: dim
                    text: filter.text ? trf("Aucun résultat", "No results") : trf("Déposez une application ici ou cliquez sur +", "Drop an app here or click +")
                }
            }
        }
    }
    Popup {
        id: choices
        property var ids: []
        property var items: []
        property bool forDelay
        width: forDelay ? 174 : 230
        height: Math.min(win.height - 32, items.length * 34 + 12, 410)
        padding: 6
        focus: true
        closePolicy: Popup.CloseOnEscape | Popup.CloseOnPressOutside
        background: Rectangle {
            radius: 9
            color: panel
            border.color: edge
        }
        onOpened: {
            options.currentIndex = Math.max(0, items.findIndex(o => o.checked));
            options.forceActiveFocus();
        }
        function applyChoice(o) {
            if (!o || o.disabled)
                return;
            close();
            if (o.val === -1)
                customDialog.open();
            else
                win.applyCommand(forDelay ? {
                    op: "rule",
                    ids: ids,
                    delay: o.val
                } : {
                    op: "rule",
                    ids: ids,
                    action: o.val
                });
        }
        contentItem: ListView {
            id: options
            clip: true
            model: choices.items
            boundsBehavior: Flickable.StopAtBounds
            Keys.onReturnPressed: choices.applyChoice(choices.items[currentIndex])
            ScrollBar.vertical: ScrollBar {}
            delegate: ItemDelegate {
                required property var modelData
                required property int index
                width: options.width
                height: 34
                enabled: !modelData.disabled
                hoverEnabled: true
                onHoveredChanged: if (hovered)
                    options.currentIndex = index
                background: Rectangle {
                    radius: 5
                    color: parent.hovered || parent.index === options.currentIndex ? mark : "transparent"
                }
                contentItem: RowLayout {
                    Label {
                        Layout.preferredWidth: 18
                        text: modelData.checked ? "✓" : ""
                        color: blue
                    }
                    Label {
                        Layout.fillWidth: true
                        text: modelData.label
                        color: parent.parent.enabled ? ink : dim
                    }
                }
                onClicked: choices.applyChoice(modelData)
            }
        }
    }
    Sheet {
        id: customDialog
        width: 310
        contentItem: ColumnLayout {
            spacing: 14
            Label {
                text: trf("Minutes d’inactivité", "Minutes of inactivity")
                font.bold: true
            }
            NumberField {
                id: customValue
                from: 1
                to: 10080
                editable: true
                Layout.fillWidth: true
            }
            RowLayout {
                Layout.alignment: Qt.AlignRight
                Btn {
                    text: trf("Annuler", "Cancel")
                    onClicked: customDialog.close()
                }
                Btn {
                    text: trf("Valider", "Apply")
                    primary: true
                    onClicked: {
                        win.applyCommand({
                            op: "rule",
                            ids: choices.ids,
                            delay: customValue.value
                        });
                        customDialog.close();
                    }
                }
            }
        }
    }
    component Selector: ComboBox {
        id: selector
        implicitHeight: 36
        hoverEnabled: true
        background: Rectangle {
            radius: 7
            color: panel
            border.color: selector.activeFocus || selector.hovered ? blue : edge
        }
        indicator: Label {
            anchors.right: parent.right
            anchors.rightMargin: 12
            anchors.verticalCenter: parent.verticalCenter
            text: mac ? "⌄" : "\ue70d"
            font.family: mac ? win.font.family : "Segoe Fluent Icons"
            font.pixelSize: 11
            color: dim
        }
        delegate: ItemDelegate {
            required property int index
            width: selector.width - 10
            height: 34
            hoverEnabled: true
            contentItem: Label {
                text: (index === selector.currentIndex ? "✓  " : "     ") + selector.model[index]
                color: ink
                verticalAlignment: Text.AlignVCenter
            }
            background: Rectangle {
                radius: 5
                color: parent.hovered || selector.highlightedIndex === parent.index ? mark : "transparent"
            }
        }
        popup: Popup {
            y: selector.height + 4
            width: selector.width
            implicitHeight: contentItem.implicitHeight + 10
            padding: 5
            background: Rectangle {
                color: panel
                radius: 8
                border.color: edge
            }
            contentItem: ListView {
                clip: true
                implicitHeight: contentHeight
                model: selector.popup.visible ? selector.delegateModel : null
                currentIndex: selector.highlightedIndex
            }
        }
    }
    component Adjust: Rectangle {
        required property var field
        property bool more: false
        implicitWidth: 34
        implicitHeight: 34
        x: more ? field.width - width - 1 : 1
        y: 1
        color: (more ? field.up.hovered : field.down.hovered) ? hover : "transparent"
        radius: 6
        Label {
            anchors.centerIn: parent
            font.pixelSize: 18
            text: parent.more ? "+" : "−"
            color: blue
        }
    }
    component NumberField: SpinBox {
        id: numField
        implicitHeight: 36
        hoverEnabled: true
        background: Rectangle {
            radius: 7
            color: panel
            border.color: numField.activeFocus || numField.hovered ? blue : edge
        }
        up.indicator: Adjust {
            field: numField
            more: true
        }
        down.indicator: Adjust {
            field: numField
        }
    }
    component Heading: Label {
        font.pixelSize: 16
        font.weight: Font.DemiBold
        color: ink
    }
    component Toggle: CheckBox {
        id: check
        spacing: 9
        leftPadding: 0
        hoverEnabled: true
        indicator: Rectangle {
            width: 18
            height: 18
            radius: 5
            y: Math.round((check.height - height) / 2)
            color: check.checked ? "#096ac6" : panel
            border.color: check.checked || check.hovered ? blue : dim
            Label {
                anchors.centerIn: parent
                text: check.checked ? "✓" : ""
                color: "white"
                font.weight: Font.Bold
            }
        }
        contentItem: Label {
            text: check.text
            color: check.hovered ? blue : ink
            leftPadding: 27
            verticalAlignment: Text.AlignVCenter
        }
    }
    Sheet {
        id: settings
        width: 482
        onAboutToShow: {
            theme.currentIndex = cfg.theme;
            lang.currentIndex = cfg.en ? 1 : 0;
            tips.checked = cfg.tips;
            start.checked = cfg.start;
            autoAdd.checked = cfg.auto;
            memory.value = cfg.threshold;
            delay.value = cfg.delay;
            saveError.visible = false;
        }
        contentItem: ColumnLayout {
            spacing: 11
            Heading {
                text: trf("Apparence", "Appearance")
            }
            RowLayout {
                Label {
                    text: trf("Thème", "Theme")
                    Layout.fillWidth: true
                }
                Selector {
                    id: theme
                    Layout.preferredWidth: 204
                    model: en ? ["Follow system", "Light", "Dark"] : ["Suivre le système", "Clair", "Sombre"]
                }
            }
            RowLayout {
                Label {
                    text: trf("Langue", "Language")
                    Layout.fillWidth: true
                }
                Selector {
                    id: lang
                    Layout.preferredWidth: 204
                    model: ["Français", "English"]
                }
            }
            Toggle {
                id: tips
                text: trf("Afficher les infobulles", "Show tooltips")
            }
            Toggle {
                id: start
                visible: !mac
                enabled: !cfg.preview
                text: trf("Ouvrir Quitter à la connexion Windows", "Open Quitter when I sign in to Windows")
            }
            Rectangle {
                Layout.fillWidth: true
                Layout.preferredHeight: 1
                color: edge
            }
            Heading {
                text: trf("Nouvelles applications", "New apps")
            }
            RowLayout {
                Label {
                    text: trf("Délai d’inactivité par défaut", "Default idle time")
                    Layout.fillWidth: true
                }
                NumberField {
                    id: delay
                    from: 1
                    to: 10080
                    editable: true
                    Layout.preferredWidth: 204
                    textFromValue: v => v + " min"
                    valueFromText: t => parseInt(t, 10) || 1
                }
            }
            Toggle {
                id: autoAdd
                visible: !mac
                text: trf("Ajouter automatiquement les applications gourmandes", "Automatically add apps with high memory use")
            }
            RowLayout {
                Layout.leftMargin: 27
                visible: !mac
                enabled: autoAdd.checked
                opacity: enabled ? 1 : 0.55
                Label {
                    text: trf("À partir de", "Memory threshold")
                    Layout.fillWidth: true
                }
                NumberField {
                    id: memory
                    from: 100
                    to: 65536
                    editable: true
                    Layout.preferredWidth: 204
                    textFromValue: v => v + trf(" Mo de RAM", " MB of RAM")
                    valueFromText: t => parseInt(t, 10) || 100
                }
            }
            Label {
                id: saveError
                visible: false
                color: "#d94747"
                text: trf("Enregistrement impossible.", "Could not save settings.")
            }
            RowLayout {
                Layout.topMargin: 10
                Btn {
                    text: trf("À propos", "About")
                    onClicked: about.open()
                }
                Item {
                    Layout.fillWidth: true
                }
                Btn {
                    text: trf("Annuler", "Cancel")
                    onClicked: settings.close()
                }
                Btn {
                    text: trf("Enregistrer", "Save")
                    primary: true
                    onClicked: {
                        if (!win.send({
                            op: "settings",
                            tips: tips.checked,
                            start: start.checked,
                            auto: autoAdd.checked,
                            delay: delay.value,
                            threshold: memory.value,
                            theme: theme.currentIndex,
                            en: lang.currentIndex === 1
                        })) {
                            saveError.visible = true;
                            return;
                        }
                        win.applyCommand({
                            op: "load"
                        });
                        win.ruleStates = {};
                        settings.close();
                    }
                }
            }
        }
    }
    Sheet {
        id: about
        width: 352
        contentItem: ColumnLayout {
            spacing: 12
            Heading {
                text: "Quitter " + cfg.version
            }
            Label {
                text: trf("Technologies", "Technologies")
                color: dim
            }
            Label {
                text: "Rust 2024  /  Qt Quick  /  QML"
            }
            Label {
                text: trf("Auteur", "Author")
                color: dim
            }
            Label {
                text: "Nicolas Richard"
            }
            Label {
                visible: cfg.contact.length > 0
                text: cfg.contact
                color: blue
                TapHandler {
                    onTapped: Qt.openUrlExternally("mailto:" + cfg.contact)
                }
            }
            Btn {
                text: "OK"
                Layout.alignment: Qt.AlignRight
                primary: true
                onClicked: about.close()
            }
        }
    }
    Sheet {
        id: picker
        width: Math.min(548, win.width - 36)
        height: Math.min(580, win.height - 36)
        property var apps: []
        property var ids: []
        property bool loading: false
        onOpened: {
            ids = [];
            apps = [];
            find.clear();
            find.forceActiveFocus();
            win.send({
                op: "scan"
            });
            loading = true;
        }
        Timer {
            interval: 200
            running: picker.visible && picker.loading
            repeat: true
            onTriggered: {
                const result = win.send({
                    op: "catalog"
                });
                if (result !== null) {
                    picker.apps = result;
                    picker.loading = false;
                }
            }
        }
        contentItem: ColumnLayout {
            spacing: 12
            Heading {
                text: trf("Ajouter des applications", "Add apps")
            }
            SearchBox {
                id: find
            }
            ListView {
                id: catalog
                Layout.fillHeight: true
                Layout.fillWidth: true
                clip: true
                ScrollBar.vertical: ScrollBar {}
                model: picker.apps.filter(a => a.label.toLocaleLowerCase().includes(find.text.trim().toLocaleLowerCase()))
                Label {
                    anchors.centerIn: parent
                    visible: catalog.count === 0
                    color: dim
                    text: picker.loading ? trf("Recherche en cours…", "Finding apps…") : trf("Aucun résultat", "No results")
                }
                delegate: ItemDelegate {
                    id: option
                    required property var modelData
                    property bool chosen: picker.ids.includes(modelData.key)
                    width: catalog.width
                    height: 42
                    hoverEnabled: true
                    rightPadding: 16
                    background: Rectangle {
                        radius: 6
                        color: option.chosen ? mark : option.hovered ? hover : "transparent"
                    }
                    contentItem: RowLayout {
                        Label {
                            Layout.preferredWidth: 20
                            text: option.chosen ? "✓" : "○"
                            color: blue
                        }
                        AppIcon {
                            appKey: option.modelData.key
                            name: option.modelData.label
                        }
                        Label {
                            Layout.fillWidth: true
                            text: option.modelData.label
                            elide: Text.ElideRight
                            textFormat: Text.PlainText
                        }
                        Label {
                            color: dim
                            text: option.modelData.running ? trf("Ouverte", "Open") : ""
                        }
                    }
                    onClicked: picker.ids = chosen ? picker.ids.filter(k => k !== modelData.key) : picker.ids.concat(modelData.key)
                }
            }
            RowLayout {
                Layout.alignment: Qt.AlignRight
                Btn {
                    text: trf("Annuler", "Cancel")
                    onClicked: picker.close()
                }
                Btn {
                    primary: true
                    enabled: picker.ids.length > 0
                    text: trf("Ajouter", "Add") + (picker.ids.length ? " (" + picker.ids.length + ")" : "")
                    onClicked: {
                        win.applyCommand({
                            op: "add",
                            ids: picker.ids
                        });
                        picker.close();
                        filter.clear();
                    }
                }
            }
        }
    }
    function addUrls(urls) {
        let paths = [];
        for (let url of urls) {
            let path = url.toString();
            if (!path.startsWith("file:///"))
                continue;
            try {
                paths.push(decodeURIComponent(path.slice(mac ? 7 : 8)));
            } catch (e) {}
        }
        const count = send({
            op: "files",
            paths: paths
        });
        applyCommand({
            op: "load"
        });
        if (count)
            filter.clear();
        else
            rejected.open();
    }
    FileDialog {
        id: files
        fileMode: FileDialog.OpenFiles
        nameFilters: mac ? ["Applications (*.app)"] : ["Applications (*.exe *.lnk)"]
        onAccepted: win.addUrls(selectedFiles)
    }
    Sheet {
        id: rejected
        contentItem: ColumnLayout {
            Label {
                text: trf("Application déjà suivie ou non reconnue.", "App already listed or not recognized.")
            }
            Btn {
                text: "OK"
                Layout.alignment: Qt.AlignRight
                onClicked: rejected.close()
            }
        }
    }
    DropArea {
        anchors.fill: parent
        onDropped: drop => {
            if (drop.hasUrls)
                win.addUrls(drop.urls);
        }
        Rectangle {
            anchors.fill: parent
            visible: parent.containsDrag
            color: panel
            opacity: 0.96
            border.color: blue
            border.width: 2
            radius: 10
            Heading {
                anchors.centerIn: parent
                text: trf("Déposer ici", "Drop here")
            }
        }
    }
    Timer {
        running: win.capture
        interval: 600
        onTriggered: {
            const args = cfg.testArgs;
            if (args.includes("--english"))
                win.en = true;
            if (args.includes("--light"))
                win.mode = 1;
            if (args.includes("--dark"))
                win.mode = 2;
            if (args.includes("--settings"))
                settings.open();
            if (args.includes("--picker")) {
                picker.open();
                shot.interval = 5000;
            }
            if (args.includes("--actions") && rows.length)
                choose(0, false, headers);
            shot.start();
        }
    }
    Timer {
        id: shot
        interval: 1100
        onTriggered: (settings.visible ? settings.contentItem : picker.visible ? picker.contentItem : choices.visible ? options : body).grabToImage(result => {
            result.saveToFile("preview.png");
            Qt.quit();
        })
    }
}
