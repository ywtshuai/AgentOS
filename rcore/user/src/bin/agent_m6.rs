#![no_std]
#![no_main]

extern crate user_lib;

use core::mem::size_of;
use core::ptr::read_volatile;
use user_lib::{
    AgentInfo, FileAttrSetRequest, TOOL_PARAM_FILE_OWNER, TOOL_PARAM_FILE_TAG,
    TOOL_PARAM_FILE_TYPE, TOOL_QUERY_FILE, TOOL_VALUE_U64, ToolFileQueryResult, ToolParam,
    ToolRequest, ToolResponse, agent_create, agent_info, file_attr_delete, file_attr_set, println,
    tool_call,
};

const AGENT_TYPE: usize = 61;
const TYPE_MEMORY: usize = 1;
const TYPE_LOG: usize = 2;
const OWNER_AGENT_A: usize = 11;
const OWNER_AGENT_B: usize = 12;
const TAG_SOCIAL: usize = 21;
const TAG_SYSTEM: usize = 22;

unsafe fn read_context<T: Copy>(info: &AgentInfo, offset: usize) -> T {
    unsafe { read_volatile((info.agent_context_base + offset) as *const T) }
}

fn set_attr(path: &'static str, file_type: usize, owner: usize, tag: usize, priority: usize) {
    let request = FileAttrSetRequest {
        path_ptr: path.as_ptr() as usize,
        file_type,
        owner,
        tag,
        priority,
    };
    assert_eq!(file_attr_set(&request), 0);
}

fn query_files(info: &AgentInfo, owner: usize, tag: usize) -> ToolFileQueryResult {
    let request = ToolRequest {
        tool_id: TOOL_QUERY_FILE,
        param_count: 3,
        params: [
            ToolParam {
                key_id: TOOL_PARAM_FILE_TYPE,
                value_type: TOOL_VALUE_U64,
                value: TYPE_MEMORY,
            },
            ToolParam {
                key_id: TOOL_PARAM_FILE_OWNER,
                value_type: TOOL_VALUE_U64,
                value: owner,
            },
            ToolParam {
                key_id: TOOL_PARAM_FILE_TAG,
                value_type: TOOL_VALUE_U64,
                value: tag,
            },
            ToolParam::default(),
        ],
    };
    let mut response = ToolResponse::default();
    assert_eq!(tool_call(&request, &mut response), 0);
    assert_eq!(response.status, 0);
    assert_eq!(response.result_len, size_of::<ToolFileQueryResult>());
    unsafe { read_context(info, response.result_offset) }
}

#[unsafe(no_mangle)]
fn main() -> i32 {
    println!("[agent_m6] Task 4: file attribute query as an Agent-friendly semantic directory.");
    println!("[check] Create Agent and register semantic file attributes.");
    assert_eq!(agent_create(AGENT_TYPE, 0, 8192), 0);
    let mut info = AgentInfo::default();
    assert_eq!(agent_info(-1, &mut info), 0);

    set_attr("m6_a\0", TYPE_MEMORY, OWNER_AGENT_A, TAG_SOCIAL, 5);
    set_attr("m6_b\0", TYPE_MEMORY, OWNER_AGENT_B, TAG_SOCIAL, 9);
    set_attr("m6_c\0", TYPE_LOG, OWNER_AGENT_B, TAG_SYSTEM, 3);
    set_attr("m6_d\0", TYPE_LOG, OWNER_AGENT_B, TAG_SOCIAL, 4);
    println!("[result] Registered type/owner/tag/priority attributes for 4 logical files.");

    println!("[check] Query files by type=memory AND owner=Agent-B AND tag=social.");
    let result = query_files(&info, OWNER_AGENT_B, TAG_SOCIAL);
    assert_eq!(result.total_matches, 1);
    assert_eq!(result.returned, 1);
    assert_eq!(result.items[0].file_type, TYPE_MEMORY);
    assert_eq!(result.items[0].owner, OWNER_AGENT_B);
    assert_eq!(result.items[0].tag, TAG_SOCIAL);
    assert_eq!(result.items[0].path_len, 4);
    assert_eq!(result.items[0].path[0], b'm');
    assert_eq!(result.items[0].path[3], b'b');
    println!(
        "[result] query_file matches={} traversal={} indexed={}",
        result.total_matches,
        result.traversal_visits, result.indexed_visits
    );
    assert!(result.traversal_visits > result.indexed_visits);

    println!("[check] Delete matched file attribute and query again.");
    assert_eq!(file_attr_delete("m6_b\0"), 0);
    let after_delete = query_files(&info, OWNER_AGENT_B, TAG_SOCIAL);
    assert_eq!(after_delete.total_matches, 0);
    println!("[result] Deleted attribute no longer appears in query results.");

    println!("[agent_m6] passed");
    0
}
