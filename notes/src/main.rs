use clap::{Parser, Subcommand};
use std::fs;
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "notes")]
struct Cli {
    #[command(subcommand)]
    cmd: Option<Cmd>,

    /// 默认 ta, 直接写内容
    #[arg(trailing_var_arg = true)]
    args: Vec<String>,
}

#[derive(Subcommand)]
enum Cmd {
    /// 添加待办
    Ta {
        args: Vec<String>,
    },
    /// 完成待办
    Td {
        keyword: Vec<String>,
    },
    /// 删除待办
    Tr {
        keyword: Vec<String>,
    },
    /// 记录灵感
    Na {
        content: Vec<String>,
    },
    /// 灵感已实现
    Nd {
        keyword: Vec<String>,
    },
    /// 删除灵感
    Nr {
        keyword: Vec<String>,
    },
    /// 查看待办
    Ls,
}

fn main() {
    let cli = Cli::parse();
    match cli.cmd {
        Some(Cmd::Ls) => cmd_ls(),
        Some(Cmd::Ta { args }) => cmd_ta(args),
        Some(Cmd::Td { keyword }) => cmd_td(keyword),
        Some(Cmd::Tr { keyword }) => cmd_tr(keyword),
        None => cmd_ta(cli.args),
        _ => {}
    }
}

fn todo_path() -> PathBuf {
    dirs::home_dir().unwrap().join("projects/ssg/myblog/content/notes/todo.md")
}

fn note_path() -> PathBuf {
    dirs::home_dir().unwrap().join("projects/ssg/myblog/content/notes/note.md")
}

fn cmd_ls() {
    let content = fs::read_to_string(todo_path()).unwrap_or_default();
    let todos: Vec<&str> = content.lines()
        .filter(|l| l.contains("- [ ]"))
        .collect();
    if todos.is_empty() {
        println!(" (空) ");
    } else {
        todos.iter().for_each(|l| println!("{}", l));
    }
}

use chrono::Local;

fn cmd_ta(args: Vec<String>) {
    if args.is_empty() {
        eprintln!("用法: notes ta [日期] 时间段 内容");
        return;
    }

    let today = Local::now().format("%Y-%m-%d").to_string();
    let (date, rest) = if is_date(&args[0]) {
        (args[0].clone(), args[1..].to_vec())
    } else {
        (today, args.clone())
    };

    let content = rest.join(" ");
    let line = format!("- [ ] {} {}", date, content);

    append_after(&todo_path(), "## 待办", &line);
    println!("✏️ 已添加：{}", line);
}

fn is_date(s: &str) -> bool {
    let parts: Vec<&str> = s.split('-').collect();
    parts.len() == 3 && parts[0].len() == 4
}

fn append_after(path: &PathBuf, marker: &str, line: &str) {
    let content = fs::read_to_string(path).unwrap_or_default();
    let new_content = content.replacen(marker, &format!("{}\n{}", marker, line), 1);
    fs::write(path, new_content).unwrap();
}

fn cmd_td(keyword: Vec<String>) {
    let kw = keyword.join(" ");
    let content = fs::read_to_string(todo_path()).unwrap_or_default();

    let matched = content.lines().find(|l| l.contains(&kw));
    let Some(matched) = matched else {
        eprintln!("❌ 找不到包含‘{}’的待办", kw);
        return;
    };

    let done = matched.replace("- [ ]", "- [✓]");
    let new_content: String = content.lines().flat_map(|l| {
        if l == matched {
            vec![]
        } else if l == "## 完成" {
            vec!["## 完成", &done]
        } else {
            vec![l]
        }
    })
    .collect::<Vec<_>>().join("\n");

    fs::write(todo_path(), new_content + "\n").unwrap();
    // println!("✅ 已完成: {}", matched);
    println!("{done}");
}

use std::io::{self, Write};

fn cmd_tr(keyword: Vec<String>) {
    let kw = keyword.join(" ");
    let content = fs::read_to_string(todo_path()).unwrap_or_default();

    let matches: Vec<&str> = content.lines().filter(|l| l.contains(&kw)).collect();
    if matches.is_empty() {
        eprintln!("❌ 找不到包含‘{kw}’的待办");
        return;
    }
    println!("找到 {} 条匹配:", matches.len());
    matches.iter().for_each(|l| println!("  {l}"));
    println!("确认删除？[y/N]");
    io::stdout().flush().unwrap();
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();

    if input.trim().to_lowercase() == "y" {
        let new_content: String = content.lines().filter(|l| !l.contains(&kw)).collect::<Vec<_>>().join("\n");
        fs::write(todo_path(), new_content + "\n").unwrap();
    } else {
        println!("已取消");
    }
}
