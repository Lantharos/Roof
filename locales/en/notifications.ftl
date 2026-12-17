## Notifications

notifications-title = Notifications
notifications-open = Open
notifications-dismiss = Dismiss
notifications-settings = Notification settings
notifications-clear-all = Clear all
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
# Shown instead of a time on notifications from the last few minutes
date-just-now = Just now

## Calendar

# $month is the month and year, such as "March 2026"; $week is the week number of the year
calendar-month-week = { $month }, week { $week }
calendar-all-day = All day
# $start and $end are times of day, such as "9:30"
calendar-event-hours = { $start } – { $end }
# An event that goes on past midnight, from $start
calendar-event-from = From { $start }
# An event that started on an earlier day and ends at $end
calendar-event-until = Until { $end }
# Joins the online meeting an event links to
calendar-join = Join
