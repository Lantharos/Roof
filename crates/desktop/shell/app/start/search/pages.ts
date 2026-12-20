export interface SettingsPage {
  id: string;
  title: string;
  symbol: string;
  keywords: string;
}

const page = (id: string, title: string, symbol: string, keywords = ""): SettingsPage => ({ id, title, symbol, keywords });

export const SETTINGS_PAGES: SettingsPage[] = [
  page("network", "start-settings-network", "network-wireless", "wifi, wireless, ethernet, wired, vpn, internet, airplane, proxy, dns, ip address, hardware address, metered"),
  page("bluetooth", "start-settings-bluetooth", "bluetooth-active", "devices, pair, headphones, speaker, visible, discoverable"),
  page("post", "start-settings-post", "post", "send files, share, nearby, phone, localsend, airdrop, receive, transfer, visible"),
  page("display", "start-settings-display", "video-display", "monitor, screen, resolution, scale, refresh rate, night light, arrangement, brightness"),
  page("sound", "start-settings-sound", "audio-speakers", "audio, volume, speakers, microphone, output, input, alerts"),
  page("power", "start-settings-power", "battery-full-charging", "battery, sleep, suspend, power mode, screen blank, lid, charge limit"),
  page("input", "start-settings-input", "input-keyboard", "keyboard, mouse"),
  page("pen", "start-settings-pen", "input-tablet", "stylus, drawing tablet, graphics tablet, wacom, palm rejection, handedness, left-handed, pressure, eraser, pen buttons, side buttons"),
  page("printers", "start-settings-printers", "printer", "printer, print, printing, test page, ink, toner, paper, airprint, scanner, print queue, cups"),
  page(
    "appearance",
    "start-settings-appearance",
    "preferences-desktop-appearance",
    "wallpaper, background, dark, light, style, accent, app icons, tinted, cursor, pointer, mouse pointer, cursor size, text size, animations, fonts, typefaces, install fonts, cursors",
  ),
  page("windows", "start-settings-windows", "focus-windows", "see-through windows, see-through, transparent windows, translucent, transparency, blur behind windows, arrange windows, tiling"),
  page("extensions", "start-settings-extensions", "application-x-addon", "extensions, add-ons, plugins, rain, desktop effects"),
  page(
    "accessibility",
    "start-settings-accessibility",
    "preferences-desktop-accessibility",
    "a11y, universal access, screen reader, orca, zoom, magnifier, large text, high contrast, contrast, reduce animations, reduce motion, cursor size, on-screen keyboard, screen keyboard, sticky keys, slow keys, bounce keys, mouse keys, dwell click, hover click, right-click, locate pointer, find pointer, visual alerts, flash, hearing, vision",
  ),
  page("privacy", "start-settings-privacy", "preferences-system-privacy", "screen lock, lock screen notifications, notification content, location, camera, microphone, recent files, file history, trash, temporary files"),
  page(
    "security",
    "start-settings-security",
    "security-high",
    "secure boot, tpm, encryption, disk encryption, drive encryption, bitlocker, luks, recovery key, check recovery key, pin, firmware, hardware security, signing key, usb, passwords, keyring, ssh, remote login, developer tools",
  ),
  page("apps", "start-settings-apps", "view-app-grid", "default apps, browser, startup, autostart, permissions, location, camera, clipboard, full access, sandbox, saved passwords"),
  page("accounts", "start-settings-accounts", "system-users", "users, online accounts, cloud, icloud, icloud drive, apple, onedrive, microsoft, dropbox, nextcloud, webdav, sync, files on demand, sign in"),
  page("language", "start-settings-language", "preferences-desktop-locale", "region, date and time"),
  page(
    "system",
    "start-settings-system",
    "software-update-available",
    "updates, about, device name, system, hardware, memory, processor, graphics, storage, organization, join, managed, company, school",
  ),
  page("network/wifi", "start-settings-network-wifi", "network-wireless"),
  page("network/ethernet", "start-settings-network-ethernet", "network-wired"),
  page("network/vpn", "start-settings-network-vpn", "network-vpn"),
  page("network/firewall", "start-settings-network-firewall", "security-high", "firewall, ports, open port, home network, public network, incoming connections, network type"),
  page("network/proxy", "start-settings-network-proxy", "preferences-system-network-proxy"),
  page("sound/custom", "start-settings-sound-custom", "audio-x-generic", "system sounds, custom sounds, sound theme, sound set, notification sound, alert sound, ringtone"),
  page("input/shortcuts", "start-settings-input-shortcuts", "preferences-desktop-keyboard-shortcuts"),
  page("input/dictation", "start-settings-input-dictation", "audio-input-microphone", "speech, voice typing, speech to text, talk, microphone, parakeet, whisper, speech models, super alt"),
  page("appearance/wallpaper", "start-settings-appearance-wallpaper", "preferences-desktop-wallpaper", "background, picture, photo, video wallpaper, live wallpaper, rain, desktop background"),
  page("appearance/colors", "start-settings-appearance-colors", "preferences-color", "dark mode, light mode, dark style, light style, night, accent color, highlight color, pure black, oled, schedule, corners"),
  page(
    "appearance/taskbar",
    "start-settings-appearance-taskbar",
    "user-desktop",
    "panel, dock, auto-hide, hide automatically, hide taskbar, floating, transparent, pinned apps, alignment, layout, islands, edit taskbar, move taskbar, start button, start menu, displays, workspace, desktop, virtual desktop",
  ),
  page("appearance/themes", "start-settings-appearance-themes", "preferences-desktop-appearance", "theme, look, save theme, import theme, export theme, share theme, theme from wallpaper"),
  page("appearance/lock", "start-settings-appearance-lock", "system-lock-screen"),
  page(
    "privacy/sharing",
    "start-settings-privacy-sharing",
    "video-display",
    "tandem, agents, screen sharing, screen recording, screencast, remote desktop, remote control, capture, who can see my screen, control my computer, revoke",
  ),
  page("security/encryption", "start-settings-security-encryption", "drive-harddisk"),
  page("security/keyring", "start-settings-security-keyring", "dialog-password"),
  page("security/remote-login", "start-settings-security-remote-login", "utilities-terminal", "ssh, sshd, remote login, remote access, authorized keys, public key, terminal, server, sign in from another device"),
  page("accounts/login", "start-settings-accounts-login", "system-lock-screen", "greeter, sign in, automatic login, autologin, session, wallpaper, users, lock screen, hidden users"),
  page("accounts/add", "start-settings-accounts-add", "list-add", "sign in, online accounts, icloud, onedrive, dropbox, nextcloud, webdav"),
  page(
    "system/update-settings",
    "start-settings-system-update-settings",
    "software-update-available",
    "automatic updates, schedule, download in the background, release channel, nightly, stable, firmware, bios, go back, previous version, rollback, nvidia, driver",
  ),
];
