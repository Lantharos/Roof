## Window menu

# Minimizes the window
title-bar-menu-hide = Hide
title-bar-menu-move = Move
title-bar-menu-resize = Resize
# Returns a maximized window to its previous size
title-bar-menu-restore = Restore
title-bar-menu-maximize = Maximize
title-bar-menu-always-on-top = Always on top
title-bar-menu-close = Close

## Taskbar menus

# Taskbar right-click menu item and screen-reader label of the corner area that minimizes all windows. "Show" is a verb.
taskbar-show-desktop = Show desktop
# Taskbar right-click menu item that opens the system monitor app.
taskbar-system-monitor = System monitor
taskbar-settings = Customise taskbar
# Menu of the keyboard layout indicator. "Show" is a verb.
taskbar-show-keyboard-layout = Show keyboard layout
taskbar-keyboard-settings = Keyboard settings
# First item in a tray app's menu. $appName is the app's name. "Open" is a verb.
tray-open-app = Open { $appName }
# Window menu item for older apps that shows them at twice the size
title-bar-menu-enlarge = Enlarge
title-bar-menu-screenshot = Take screenshot
title-bar-menu-see-through = See-through
# Keeps the window on every workspace
title-bar-menu-always-on-visible-workspace = Show on all workspaces
title-bar-menu-workspace-left = Move to workspace on the left
title-bar-menu-workspace-right = Move to workspace on the right
title-bar-menu-monitor-up = Move to display above
title-bar-menu-monitor-down = Move to display below
title-bar-menu-monitor-left = Move to display on the left
title-bar-menu-monitor-right = Move to display on the right

## Privacy indicator

privacy-camera = Camera
privacy-microphone = Microphone
# The app sees the screen
privacy-screen = Screen
# The app sees the screen and controls the keyboard and pointer
privacy-control = Screen and control
# The app records windows
privacy-windows = Windows
# Shown in place of an app's name while you dictate
privacy-dictation = Dictation
privacy-unknown-app = An app
# $name is what an app calls itself, which couldn't be checked
privacy-reported-app = “{ $name }” (name not verified)
# Ends an app's use of the camera, microphone or screen. "Stop" is a verb.
privacy-stop = Stop

printing-settings = Printer settings
printing-cancel = Cancel
printing-untitled = Untitled document
printing-printing = Printing
printing-waiting = Waiting to print
printing-connecting = Connecting to the printer
printing-stopped = Printing stopped
printing-pages-printed = { $printed ->
    [one] 1 page printed
   *[other] { $printed } pages printed
}
printing-printed = Printed on { $printer }
printing-failed = Couldn’t print on { $printer }
printing-failed-name = “{ $name }” couldn’t print
printing-unreachable = Can’t reach the printer
printing-ink-some = Some left
printing-ink-unknown = Unknown
printing-paper-empty = Out of paper
printing-paper-low = Paper is running low
printing-paper-jam = Paper is jammed
printing-toner-empty = Out of toner
printing-toner-low = Toner is low
printing-ink-empty = Out of ink
printing-ink-low = Ink is low
printing-waste-full = The ink waste tank is full
printing-door-open = A door is open
printing-cover-open = The cover is open
printing-tray-missing = A paper tray is missing
printing-offline = The printer is offline
printing-paused = The printer is paused
printing-missing-driver = This printer needs a driver Luft doesn’t have
printing-problem = The printer needs attention
printing-pages = { $printed } of { $pages } { $pages ->
    [one] page
   *[other] pages
}

privacy-typing = Typing
privacy-typing-settings = Settings

widgets-title = Widgets
widgets-add = Add widget
widgets-remove = Remove widget
widgets-glass = Glass background
widgets-size = Size
widgets-size-small = Small
widgets-size-wide = Wide
widgets-size-tall = Tall
widgets-size-large = Large
widgets-size-extra-wide = Extra wide
widgets-size-extra-large = Extra large
widgets-no-space = No space

## Desktop

home-customise = Customise
home-wallpaper = Wallpaper
home-colour = Colour
home-themes = Themes
home-taskbar = Taskbar
home-icons = Icons
home-lock = Lock screen
home-drop = Drop a picture here to use it as your wallpaper
home-cancel = Cancel
home-done = Done
home-folder = Home
home-trash = Trash
home-open = Open
home-open-folder = Open Desktop folder
home-move-trash = Move to Trash
home-light = Light
home-dark = Dark
home-pure-black = Pure black
home-rounded-window-corners = Rounded corners
home-white = White
home-glass = Glass
home-solid = Solid
home-transparent = Clear
home-accent = Accent
home-bar = Bar
home-floating = Floating
home-separate = Islands
home-small = Small
home-medium = Medium
home-large = Large
home-visible = Always visible
home-dodge = Dodge windows
home-hide = Auto-hide
home-drives = Drives
home-network = Network
home-grid = Grid
home-free = Free
home-name = Name
home-kind = Kind
home-modified = Modified
home-clock = Clock
home-sign-in = Sign in
home-fade = Fade
home-slide = Slide
home-monument = Monument
home-centered = Centred
home-stacked = Stacked
home-serif = Serif
home-heavy = Heavy
home-thin = Thin
home-above = Date above
home-below = Date below

## Widgets

widget-clock = Clock
widget-analog = Analog clock
widget-world = World clocks
widget-sun = Sun
widget-month = Month
widget-agenda = Up next
widget-countdown = Countdown
widget-weather = Weather
widget-moon = Moon
widget-photo = Photo
widget-stack = Photo stack
widget-batteries = Batteries
widget-storage = Storage
widget-network = Network
widget-sticky = Sticky note
widget-quick = Quick note
widget-options = Widget options
widget-search = Search widgets
widget-write = Write a note…
widget-drop = Drop a photo
widget-source = File or folder path
widget-five = 5 minutes
widget-hourly = Hourly
widget-daily = Daily
widget-label = Event
widget-date = YYYY-MM-DD
widget-seconds = Second hand
widget-cities = Time zones, separated by commas
widget-invalid-city = Enter a time zone like Europe/Berlin.
widget-invalid-date = Enter a date like 2027-01-01.
widget-lit = { $percent }% lit
widget-full = Full in { $days } days
widget-new = New in { $days } days
widget-join = Join
widget-empty = No upcoming events
widget-set-date = Choose a date in Widget options
widget-days = { $count } days
widget-hours = { $count } hours
widget-location = No weather data
widget-daylight = { $hours } h of daylight
widget-available = Free of { $total }
widget-ac = No battery
widget-charging = Charging
widget-rate = { $value }/s
widget-strength = Signal { $value }%
home-disconnect = Disconnect
home-both = Both
home-surfaces = Menus
home-windows = Windows
home-see-through = See-through
home-widgets = Widgets
home-luca = Luca
home-maris = Maris
home-rina = Rina
home-frosted = Frosted
home-fluted = Fluted
home-everything = Everything
home-new-folder = New folder…
home-rename = Rename…
home-pinned = Pinned apps
home-badges = Badges
home-primary = Main display
home-all = All displays
home-apps = Match other apps
home-auto = Auto
home-fit = Fit
home-fill = Fill
home-span = Span
home-shuffle = Shuffle

widget-note-title = Title
widget-time = HH:MM
widget-choose-date = Choose a date
widget-choose-event = Calendar event
widget-all-calendars = All calendars
widget-personal = Personal
widget-no-events = No upcoming events
home-save-theme = Save as theme…
home-theme-name = Theme name
home-theme-update = Update
home-theme-delete = Delete
home-theme-confirm = Delete for good
home-theme-error = Couldn't save the theme
home-theme-copy = { $name } copy
home-arrange = Arrange…
home-start-panel = Start panel
home-start-palette = Command palette
home-start-pin = Pin new apps to Start
home-arrange-start = Start
home-arrange-apps = Apps
home-arrange-tray = Tray
home-arrange-status = Quick settings
home-arrange-classic = Classic
home-arrange-split = Split
home-arrange-side = Side
home-arrange-group = Move together
home-arrange-keys = Drag an item or use Tab and the arrow keys.
