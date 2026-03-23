use std::fs;
use std::process::Command;
use std::thread;
use std::time::Duration;
use chrono::{Local, NaiveDate, NaiveTime};

/// todo desktop background image
fn main() {
    let interval = 60;
	let todo_file = dirs::home_dir().unwrap().join("projects/ssg/myblog/content/notes/todo.md").to_string_lossy().to_string();

    loop {
        println!("Cycle started at {:?}", Local::now());
        let (content, is_schedule) = current_event(&todo_file);
        println!("Content: {}", content.replace('\n', " | "));
        set_wallpaper(&content, is_schedule);
        println!("Sleeping for {} seconds...", interval);
        thread::sleep(Duration::from_secs(interval));
    }
}

// read todo.txt, return current event or full schedule
fn current_event(todo_file: &str) -> (String, bool) {
    let contents = fs::read_to_string(todo_file).unwrap_or_else(|_| String::new());
    let now_datetime = Local::now();
    let today = now_datetime.date_naive();
    let now_time = now_datetime.time();

    let mut today_tasks = Vec::new();
    let mut current_task = None;

    for line in contents.lines() {
        // 匹配 - [ ] 或 - [✓] 开头的行
        if !line.contains("- [") { continue; }

        // 跳过 "- [ ] " 或 "- [✓] " 前缀，取后面的 "date time content"
        let Some(rest) = line.split_once("] ").map(|(_, r)| r) else { continue };
        let parts: Vec<&str> = rest.splitn(3, ' ').collect();
        // parts: ["2026-03-24", "09:00-10:00", "内容"]
        if parts.len() < 3 { continue; }

        let Ok(date) = NaiveDate::parse_from_str(parts[0], "%Y-%m-%d") else { continue };
        if date != today { continue; }

        let task_line = format!("{} {}", parts[1], parts[2]);
        today_tasks.push(task_line.clone());

        if let Some((start_str, end_str)) = parts[1].split_once('-') {
            if let (Ok(start), Ok(end)) = (
                NaiveTime::parse_from_str(start_str, "%H:%M"),
                NaiveTime::parse_from_str(end_str, "%H:%M"),
            ) {
                if now_time >= start && now_time < end {
                    current_task = Some(parts[2].to_string());
                }
            }
        }
    }

    if let Some(task) = current_task {
        (task, false) // Single task mode
    } else if !today_tasks.is_empty() {
        let mut schedule = String::from("TODAY'S SCHEDULE\n\n");
        schedule.push_str(&today_tasks.join("\n"));
        (schedule, true) // Full schedule mode
    } else {
        ("FREE".to_string(), false)
    }
}

// use magick to generate image for mac desktop
fn set_wallpaper(content: &str, is_schedule: bool) {
    let timestamp = Local::now().format("%Y%m%d_%H%M%S").to_string();
    let output_path = format!("/tmp/wallpaper_{}.png", timestamp);

    let _ = Command::new("sh").arg("-c").arg("rm -f /tmp/wallpaper_*.png").status();

    const BG_W: u32 = 2880;
    const BG_H: u32 = 1864;

    let (panel_w, panel_h, font_size, interline): (u32, u32, u32, u32) = if is_schedule {
        (1900, 660, 56, 22)
    } else {
        (1500, 360, 140, 0)
    };

    let px = (BG_W - panel_w) / 2;
    let py = (BG_H - panel_h) / 2;
    let px2 = px + panel_w - 1;
    let py2 = py + panel_h - 1;
    let rect = format!("roundrectangle {},{} {},{} 24,24", px, py, px2, py2);

    // 磨玻璃效果：
    //   1. 深色渐变背景
    //   2. 将背景模糊后，用圆角矩形 mask 裁出面板区域（模拟毛玻璃）
    //   3. 叠加半透明白色面板 + 高亮描边
    //   4. 居中绘制文字
    let mut args: Vec<String> = vec![
        // 基础背景
        "(".into(), "-size".into(), format!("{}x{}", BG_W, BG_H),
        "gradient:#0d1117-#21262d".into(), ")".into(),
        // 毛玻璃层：克隆背景→模糊→用圆角矩形 mask 限定区域
        "(".into(),
            "+clone".into(), "-blur".into(), "0x28".into(),
            "-alpha".into(), "set".into(),
            "(".into(),
                "-size".into(), format!("{}x{}", BG_W, BG_H),
                "xc:black".into(), "-fill".into(), "white".into(),
                "-draw".into(), rect.clone(),
            ")".into(),
            "-compose".into(), "CopyOpacity".into(), "-composite".into(),
        ")".into(),
        "-composite".into(),
        // 半透明白色叠层（玻璃质感）
        "-fill".into(), "rgba(255,255,255,0.10)".into(),
        "-draw".into(), rect.clone(),
        // 高亮描边
        "-stroke".into(), "rgba(255,255,255,0.22)".into(),
        "-strokewidth".into(), "1".into(),
        "-fill".into(), "none".into(),
        "-draw".into(), rect.clone(),
        // 恢复描边，绘制文字
        "-stroke".into(), "none".into(),
        "-fill".into(), "white".into(),
        "-font".into(), "/Users/hamilton/Library/Fonts/SourceHanSansSC-Light.otf".into(),
        "-pointsize".into(), font_size.to_string(),
    ];

    if is_schedule {
        // 日程模式：左对齐，偏移到面板左边距，垂直居中
        let x_offset = px + 80;
        args.extend(vec![
            "-interline-spacing".into(), interline.to_string(),
            "-gravity".into(), "West".into(),
            "-annotate".into(), format!("+{}+0", x_offset), content.to_string(),
        ]);
    } else {
        // 单任务模式：完全居中
        args.extend(vec![
            "-gravity".into(), "Center".into(),
            "-annotate".into(), "0".into(), content.to_string(),
        ]);
    }

    args.push(output_path.clone());

    println!("Generating wallpaper: {}", output_path);
    let magick_result = Command::new("/opt/homebrew/bin/magick").args(&args).status();

    match magick_result {
        Ok(s) if s.success() => println!("Magick succeeded"),
        Ok(s) => eprintln!("Magick failed: {:?}", s),
        Err(e) => {
            eprintln!("magick error: {}, trying PATH fallback...", e);
            let _ = Command::new("magick").args(&args).status();
        }
    }

    let script = format!(
        "tell application \"System Events\"\n\
            set desktopCount to count desktops\n\
            repeat with i from 1 to desktopCount\n\
                set picture of desktop i to POSIX file \"{}\"\n\
            end repeat\n\
        end tell\n\
        tell application \"Finder\" to set desktop picture to POSIX file \"{}\"",
        output_path, output_path
    );

    match Command::new("osascript").args(&["-e", &script]).output() {
        Ok(o) if o.status.success() => println!("Wallpaper updated."),
        Ok(o) => {
            eprintln!("Osascript failed: {:?}", o.status);
            eprintln!("Stderr: {}", String::from_utf8_lossy(&o.stderr));
        }
        Err(e) => eprintln!("Osascript error: {}", e),
    }
}
