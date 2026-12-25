## Notifications

notifications-title = Notifications
notifications-open = Open
notifications-dismiss = Dismiss
notifications-settings = Notification settings
notifications-clear-all = Clear all
# Tooltip of the button that clears one app’s notifications
notifications-clear-app = Clear notifications from { $app }
notifications-show-less = Show less
# Button that expands a group of notifications; $count is how many are hidden
notifications-more =
    { $count ->
        [one] { $count } more
       *[other] { $count } more
    }
# Button that opens the reply field on a notification
messages-reply = Reply
# Placeholder of the reply field on a notification
messages-reply-placeholder = Write a reply
notifications-send-reply = Send reply
notifications-media-previous = Previous track
notifications-media-next = Next track
notifications-media-play = Play
notifications-media-pause = Pause
# Shown instead of a time on notifications from the last few minutes
date-just-now = Just now

## Calendar

# $month is the month and year, such as "March 2026"; $week is the week number of the year
calendar-month-week = { $month }, week { $week }
calendar-all-day = All day
calendar-previous-month = Previous month
calendar-next-month = Next month
# $start and $end are times of day, such as "9:30"
calendar-event-hours = { $start } – { $end }
# An event that goes on past midnight, from $start
calendar-event-from = From { $start }
# An event that started on an earlier day and ends at $end
calendar-event-until = Until { $end }
# Joins the online meeting an event links to
calendar-join = Join
notification-app-unknown = Couldn’t find this app.
notification-title-needed = This notification needs a title.
notification-invalid-buttons = Couldn’t read the notification buttons.
calendar-source = Calendar

notifications-lock-screen-content = Show notification content on the lock screen
network-menu-sign-in = Sign in to the network
drive-unlock-retry = Incorrect password. Try again.
autorun-connected = “{ $driveName }” connected
autorun-ready = The drive is ready to use
autorun-open-with = Open with { $appName }
post-sent-text = { $device } sent you text
post-text-copied = Copied text from { $device }
post-copy = Copy
post-open-link = Open link
post-incoming = Files from { $device }
post-decline = Decline
post-accept = Accept
post-trust = Always accept
post-cancel = Cancel
post-arrived = Received from { $device }
post-complete = Sent to { $device }
post-interrupted = Transfer with { $device } stopped
post-open = Open
post-send-text = Send text
post-show-folder = Show in folder
