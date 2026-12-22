use scratch_engine::Engine;
use scratch_engine::seed::SeedProvider;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let engine = Engine::new(Box::new(SeedProvider::defa
        ult()));

    match args.first().map(String::as_str) {
        Some("list") => match run_list(&engine) {
            Ok(()) => ExitCode::SUCCESS,
            Err(err) => {
                eprintln!("Lỗi: {err}");
                ExitCode::FAILURE
            }
        },
        Some("show") => {
            let Some(acc_id) = args.get(1) else {
                eprintln!("Thiếu tham số. Cách dùng: scratch-cli show <account_id> <message_id>");
                return ExitCode::FAILURE;
            };
            let Some(msg_id) = args.get(2) else {
                eprintln!(
                    "Thiếu <message_id>. Cách dùng: scratch-cli show <account_id> <message_id>"
                );
                return ExitCode::FAILURE;
            };
            match engine.get_message(acc_id, msg_id) {
                Ok(body) => {
                    println!("=== [{acc_id}] {msg_id} ===");
                    println!(
                        "{}",
                        body.text_plain
                            .as_deref()
                            .unwrap_or("(không có nội dung text)")
                    );
                    ExitCode::SUCCESS
                }
                Err(err) => {
                    eprintln!("Lỗi khi mở thư: {err}");
                    ExitCode::FAILURE
                }
            }
        }
        _ => {
            eprintln!(
                "Cách dùng:\n  scratch-cli list\n  scratch-cli show <account_id> <message_id>"
            );
            ExitCode::FAILURE
        }
    }
}

fn run_list(engine: &Engine) -> Result<(), String> {
    let accounts = engine.accounts().map_err(|e| e.to_string())?;
    let mut total = 0usize;

    for acc in accounts {
        let msgs = engine.list_messages(&acc.id).map_err(|e| e.to_string())?;
        println!("== {} ({}) : {} thư ==", acc.id, acc.email, msgs.len());
        for m in msgs {
            let mark = if m.is_unread { "*" } else { " " };
            println!(
                "  [{mark}] {} | {}",
                m.id,
                m.subject.as_deref().unwrap_or("(No subject)")
            );
            total += 1;
        }
    }
    println!("Tổng cộng: {total} thư");
    Ok(())
}
