use std::fs::OpenOptions;
use std::io::{self, Write};
use std::time::Duration;
use std::thread::sleep;

fn main() -> io::Result<()> {
    // Open /dev/hidg0 for writing
    let mut file = OpenOptions::new()
        .write(true)
        .open("/dev/hidg0")?;

    // Example HID report (you’ll need to adjust for your descriptor)
    // Here: [report_id, button, x, y]
    let mut report: [u8; 12] = [0x03, 0x0f, 0x7f, 0x7f, 0x7f, 0x7f, 0x00, 0x00, 0x00, 0x00, 0x00, 0x64];

    println!("Writing HID reports to /dev/hidg0...");
    while true {
        for i in 0..0xff {
            report[1] = i % 8 as u8; // just change button field for demo
            report[2] = i as u8; // just change button field for demo
            report[3] = i as u8; // just change button field for demo
            file.write_all(&report)?;
            file.flush()?; // ensure it's written immediately
            println!("Sent report: {:?}", report);
            sleep(Duration::from_millis(100));
        }
    }

    Ok(())
}