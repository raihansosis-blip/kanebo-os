var panel = new Panel
var panelScreen = panel.screen

// No need to set panel.location as ShellCorona::addPanel will automatically pick one available edge

// For an Icons-Only Task Manager on the bottom, *3 is too much, *2 is too little
// Round down to next highest even number since the Panel size widget only displays
// even numbers
// Kanebo: never below 40 px, otherwise the clock text is clipped on small screens
panel.height = Math.max(2 * Math.floor(gridUnit * 2.5 / 2), 40)
panel.location = "top"
// Kanebo: pin the thickness and make the bar opaque (the panel style may not set them)
panel.currentConfigGroup = ["General"]
panel.writeConfig("thickness", 44)
panel.currentConfigGroup = []
panel.writeConfig("opacity", "opaque")

// Restrict horizontal panel to a maximum size of a 21:9 monitor
const maximumAspectRatio = 21/9;
if (panel.formFactor === "horizontal") {
    const geo = screenGeometry(panelScreen);
    const maximumWidth = Math.ceil(geo.height * maximumAspectRatio);

    if (geo.width > maximumWidth) {
        panel.alignment = "center";
        panel.minimumLength = maximumWidth;
        panel.maximumLength = maximumWidth;
    }
}

var kickoff = panel.addWidget("org.kde.plasma.kickoff")
kickoff.currentConfigGroup = ["Shortcuts"]
kickoff.writeConfig("global", "Alt+F1")
// Kanebo: always show the Arch logo as the start button
kickoff.currentConfigGroup = ["General"]
kickoff.writeConfig("icon", "archlinux-logo")

var bpanel = new Panel
bpanel.location = "bottom"
bpanel.lengthMode = "fit"
bpanel.hiding = "dodgewindows"
bpanel.height = 64
bpanel.currentConfigGroup = ["General"]
bpanel.writeConfig("thickness", 64)

let taskBar = bpanel.addWidget("org.kde.plasma.icontasks")
taskBar.currentConfigGroup = ["General"]
taskBar.writeConfig("launchers", [
    "preferred://filemanager",
    "preferred://browser",
    "applications:org.kde.konsole.desktop",
    "applications:systemsettings.desktop",
])
panel.addWidget("org.kde.plasma.appmenu")
panel.addWidget("org.kde.plasma.panelspacer")
panel.addWidget("org.kde.plasma.marginsseparator")
panel.addWidget("org.kde.plasma.systemtray")
panel.addWidget("org.kde.plasma.marginsseparator")
var clock = panel.addWidget("org.kde.plasma.digitalclock")
clock.currentConfigGroup = ["Appearance"]
clock.writeConfig("fontFamily", "Noto Sans")
clock.writeConfig("fontSize", 10)
panel.addWidget("org.kde.plasma.showdesktop")

// Kanebo OS: use the dark MacTahoe wallpaper so the glass panel has a proper backdrop
var desktopsArray = desktopsForActivity(currentActivity());
for (var j = 0; j < desktopsArray.length; j++) {
    desktopsArray[j].wallpaperPlugin = "org.kde.image";
    desktopsArray[j].currentConfigGroup = ["Wallpaper", "org.kde.image", "General"];
    desktopsArray[j].writeConfig("Image", "file://" + userDataPath("data") + "/wallpapers/MacTahoe-Dark/contents/images/3840x2160.jpeg");
}

