#![no_std]
#![no_main]

#[macro_use]
extern crate user_lib;

use user_lib::{AgentInfo, agent_info, fork, waitpid};

#[unsafe(no_mangle)]
pub fn main() -> i32 {
    println!("[agent_m1] Task 1 smoke test: normal processes remain non-Agent processes.");
    let mut info = AgentInfo::default();
    println!("[check] Query current ordinary process with sys_agent_info.");
    assert_eq!(agent_info(-1, &mut info), -2);
    println!("[result] Kernel correctly reports: current process is not an Agent.");

    let pid = fork();
    if pid == 0 {
        println!("[check] Child ordinary process should also be non-Agent.");
        assert_eq!(agent_info(-1, &mut info), -2);
        println!("[result] Child process is isolated from Agent metadata.");
        return 0;
    }

    println!("[check] Parent queries child pid before child becomes an Agent.");
    assert_eq!(agent_info(pid, &mut info), -2);
    println!("[result] Ordinary parent/child processes coexist with Agent extensions.");

    let mut exit_code = 0;
    let wait_pid = waitpid(pid as usize, &mut exit_code);
    assert_eq!(wait_pid, pid);
    assert_eq!(exit_code, 0);
    println!("[agent_m1] passed");
    0
}
