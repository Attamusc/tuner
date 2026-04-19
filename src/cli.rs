use std::env;
use std::process;

/// What the binary should do after parsing CLI args.
pub enum Mode {
    /// Launch the interactive TUI (default, no args).
    Tui,
    /// Print a shell integration script to stdout, then exit.
    InitShell,
}

pub fn parse() -> Mode {
    let args: Vec<String> = env::args().skip(1).collect();

    match args.as_slice() {
        [] => Mode::Tui,
        [cmd] if cmd == "init" => {
            eprintln!("usage: tuner init <shell>");
            eprintln!("  supported shells: zsh");
            process::exit(1);
        }
        [cmd, shell] if cmd == "init" => match shell.as_str() {
            "zsh" => Mode::InitShell,
            other => {
                eprintln!("unsupported shell: {other}");
                eprintln!("  supported shells: zsh");
                process::exit(1);
            }
        },
        _ => {
            eprintln!("usage: tuner [init <shell>]");
            process::exit(1);
        }
    }
}

pub fn print_zsh_init() {
    print!(
        r#"_tuner_widget() {{
  emulate -L zsh
  zle -I

  # Disable bracketed paste so the terminal doesn't inject escape
  # sequences into the input buffer while the TUI is running.
  if [[ -n $zle_bracketed_paste ]]; then
    print -nr ${{zle_bracketed_paste[2]}} >${{TTY:-/dev/tty}}
  fi

  tuner < /dev/tty

  if [[ -n $zle_bracketed_paste ]]; then
    print -nr ${{zle_bracketed_paste[1]}} >${{TTY:-/dev/tty}}
  fi

  zle reset-prompt
}}

zle -N tuner-widget _tuner_widget
bindkey '^F' tuner-widget
"#
    );
}
