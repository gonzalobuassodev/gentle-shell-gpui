//! What a split beside a pane opens, from what that pane is: a pane of this
//! computer splits into another of its own kind here, a pane following
//! another machine's session splits into a new agent session there, in the
//! folder that session works in, and another machine's terminal splits into
//! another terminal of that machine, in the folder that machine lists for
//! its shell — never into one of this computer's (`gentle-shell-gpui#1372`,
//! `gentle-shell-gpui#1`). Another machine's files have nothing of this
//! computer to open beside them.

use std::path::PathBuf;

/// The folder a new session on another machine starts in when that machine
/// doesn't list the folder of the session it splits: the account's home.
pub const HOME: &str = "~";

/// The kind of pane a split opens, as far as the choice goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SplitKind {
    Agent,
    Browser,
    Terminal,
    File,
    History,
    Canvas,
    Tower,
}

/// Another machine's place a pane works in: the machine's key, and the
/// folder there as that machine lists it for that session or that shell
/// (`None` when it doesn't list one).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RemoteSite {
    pub machine: String,
    pub folder: Option<String>,
}

/// What a pane is, as far as what a split beside it opens goes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SplitFacts {
    pub kind: SplitKind,
    /// The folder it works in on this computer.
    pub cwd: PathBuf,
    /// The file of this computer's it shows, when it shows one.
    pub file: Option<PathBuf>,
    /// Another machine's terminal it shows, when it shows one: its machine
    /// and the folder that machine lists for that shell.
    pub remote_terminal: Option<RemoteSite>,
    /// Whether it shows another machine's file or its changes.
    pub remote_file: bool,
    /// Another machine's session it follows, when it follows one.
    pub remote_session: Option<RemoteSite>,
}

/// What a split beside a pane opens.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SplitPlan {
    /// Nothing: another machine's file has no pane of this computer to open
    /// beside it.
    Nothing,
    /// A pane of this computer's, of `kind` in `target` (the pane's file for
    /// a file pane, else its folder).
    Local { kind: SplitKind, target: PathBuf },
    /// A new pane of `kind` on `machine` in `folder` there: a terminal for
    /// another machine's terminal, a new agent session for its session; the
    /// folder that session or shell works in, else the account's home.
    Remote {
        kind: SplitKind,
        machine: String,
        folder: String,
    },
}

/// What splitting `pane` opens.
pub fn plan(pane: &SplitFacts) -> SplitPlan {
    if let Some(at) = &pane.remote_terminal {
        return SplitPlan::Remote {
            kind: SplitKind::Terminal,
            machine: at.machine.clone(),
            folder: at.folder.clone().unwrap_or_else(|| HOME.to_string()),
        };
    }
    if pane.remote_file {
        return SplitPlan::Nothing;
    }
    if let Some(at) = &pane.remote_session {
        return SplitPlan::Remote {
            kind: SplitKind::Agent,
            machine: at.machine.clone(),
            folder: at.folder.clone().unwrap_or_else(|| HOME.to_string()),
        };
    }
    // Browser pages aren't created by duplicating an existing stage.
    let kind = if pane.kind == SplitKind::Browser {
        SplitKind::Agent
    } else {
        pane.kind
    };
    let target = match (kind, &pane.file) {
        (SplitKind::File, Some(file)) => file.clone(),
        _ => pane.cwd.clone(),
    };
    SplitPlan::Local { kind, target }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn here(kind: SplitKind) -> SplitFacts {
        SplitFacts {
            kind,
            cwd: PathBuf::from("/home/me/app"),
            file: None,
            remote_terminal: None,
            remote_file: false,
            remote_session: None,
        }
    }

    /// A pane following another machine's session: its tab sits in this
    /// computer's folder, which is never where the new session runs.
    fn elsewhere(folder: Option<&str>) -> SplitFacts {
        SplitFacts {
            remote_session: Some(RemoteSite {
                machine: "SHA256:studio".into(),
                folder: folder.map(str::to_string),
            }),
            ..here(SplitKind::Agent)
        }
    }

    /// A pane showing another machine's terminal, in the folder that machine
    /// lists for its shell (`None` when it lists none).
    fn terminal_there(folder: Option<&str>) -> SplitFacts {
        SplitFacts {
            remote_terminal: Some(RemoteSite {
                machine: "SHA256:studio".into(),
                folder: folder.map(str::to_string),
            }),
            ..here(SplitKind::Terminal)
        }
    }

    /// A pane of this computer's splits into the same kind in its own
    /// folder; a file pane into its file, and a browser stage into an agent.
    #[test]
    fn a_local_pane_splits_into_its_own_kind_in_its_folder() {
        for kind in [
            SplitKind::Agent,
            SplitKind::Terminal,
            SplitKind::History,
            SplitKind::Canvas,
            SplitKind::Tower,
        ] {
            assert_eq!(
                plan(&here(kind)),
                SplitPlan::Local {
                    kind,
                    target: PathBuf::from("/home/me/app")
                },
                "{kind:?}"
            );
        }
        assert_eq!(
            plan(&here(SplitKind::Browser)),
            SplitPlan::Local {
                kind: SplitKind::Agent,
                target: PathBuf::from("/home/me/app")
            }
        );
        let file = SplitFacts {
            file: Some(PathBuf::from("/home/me/app/a.txt")),
            ..here(SplitKind::File)
        };
        assert_eq!(
            plan(&file),
            SplitPlan::Local {
                kind: SplitKind::File,
                target: PathBuf::from("/home/me/app/a.txt")
            }
        );
    }

    /// A pane following another machine's session splits into a new agent
    /// session on that same machine, in the folder that session works in
    /// there, else in that machine's home.
    #[test]
    fn a_pane_of_another_machines_session_splits_into_a_session_there() {
        assert_eq!(
            plan(&elsewhere(Some("/home/me/app"))),
            SplitPlan::Remote {
                kind: SplitKind::Agent,
                machine: "SHA256:studio".into(),
                folder: "/home/me/app".into()
            }
        );
        assert_eq!(
            plan(&elsewhere(None)),
            SplitPlan::Remote {
                kind: SplitKind::Agent,
                machine: "SHA256:studio".into(),
                folder: HOME.into()
            }
        );
    }

    /// Another machine's terminal splits into another terminal of that same
    /// machine, in the folder that machine lists for the shell it shows,
    /// else in that machine's home — never into a pane of this computer's.
    #[test]
    fn another_machines_terminal_splits_into_a_terminal_there() {
        assert_eq!(
            plan(&terminal_there(Some("/srv/app"))),
            SplitPlan::Remote {
                kind: SplitKind::Terminal,
                machine: "SHA256:studio".into(),
                folder: "/srv/app".into()
            }
        );
        assert_eq!(
            plan(&terminal_there(None)),
            SplitPlan::Remote {
                kind: SplitKind::Terminal,
                machine: "SHA256:studio".into(),
                folder: HOME.into()
            }
        );
    }

    /// Another machine's file or diff has no pane of this computer to open
    /// beside it: nothing splits.
    #[test]
    fn another_machines_file_splits_into_nothing() {
        let file = SplitFacts {
            remote_file: true,
            file: Some(PathBuf::from("/home/me/app/a.txt")),
            ..here(SplitKind::File)
        };
        assert_eq!(plan(&file), SplitPlan::Nothing);
    }
}
