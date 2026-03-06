use notify_rust::Notification;

pub fn notify_work_complete() {
    let _ = Notification::new()
        .summary("vantomic — Work Complete")
        .body("Time for a break!")
        .timeout(5000)
        .show();
}

pub fn notify_break_complete() {
    let _ = Notification::new()
        .summary("vantomic — Break Over")
        .body("Back to work!")
        .timeout(5000)
        .show();
}
