//! Build mode -- multi-step mini-projects that produce real programs.
//!
//! Unlike the other modes, build exercises are longer and open-ended. The
//! user can list projects (`--list`), pick one by ID, or let RustForge
//! automatically choose the next incomplete project.

use crate::content::catalog;
use crate::content::exercise::{Exercise, Mode};
use crate::modes::learn::present_exercise;
use crate::progress::tracker::UserProgress;
use crate::ui::display;

/// Entry point for `rustforge build`. Lists available projects or presents
/// the next incomplete one. If all projects are done, shows the full list
/// so the user can pick one to redo.
pub fn run(list: bool, project_id: Option<&str>) {
    let mut progress = UserProgress::load();
    progress.update_streak();

    let projects: Vec<Exercise> = catalog::all_exercises()
        .into_iter()
        .filter(|e| e.mode == Mode::Build)
        .collect();

    if projects.is_empty() {
        display::print_header("No build projects available yet");
        return;
    }

    if list {
        display::print_header("Build Projects");
        display::print_exercise_list(&projects, &progress.completed_ids());
        return;
    }

    let project = if let Some(id) = project_id {
        match projects.iter().find(|e| e.id == id) {
            Some(p) => p.clone(),
            None => {
                eprintln!("Project '{}' not found. Use --list to see available projects.", id);
                return;
            }
        }
    } else {
        // Pick next incomplete project
        let next = projects.iter().find(|e| !progress.is_completed(&e.id));
        match next {
            Some(p) => p.clone(),
            None => {
                println!("All projects completed! Pick one to redo:");
                display::print_exercise_list(&projects, &progress.completed_ids());
                return;
            }
        }
    };

    display::print_header("Build Mode");
    println!("  Build something real. This is a multi-step project.\n");
    present_exercise(&project, &mut progress);
}
