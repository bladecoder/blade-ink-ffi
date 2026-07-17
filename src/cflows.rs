use std::os::raw::c_char;

use crate::{fail, ffi_guard, ok, read_cstr, story_mut, BINK_Result, BINK_Story};

#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[no_mangle]
pub extern "C" fn bink_story_switch_flow(
    story: *mut BINK_Story,
    flow_name: *const c_char,
    err_msg: *mut *mut c_char,
) -> BINK_Result {
    ffi_guard(err_msg, || {
        let story = match unsafe { story_mut(story, err_msg) } {
            Ok(story) => story,
            Err(result) => return result,
        };
        let flow_name = match unsafe { read_cstr(flow_name, err_msg, "flow_name") } {
            Ok(flow_name) => flow_name,
            Err(result) => return result,
        };
        match story.story.switch_flow(flow_name) {
            Ok(_) => ok(),
            Err(e) => fail(err_msg, e.to_string()),
        }
    })
}

#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[no_mangle]
pub extern "C" fn bink_story_remove_flow(
    story: *mut BINK_Story,
    flow_name: *const c_char,
    err_msg: *mut *mut c_char,
) -> BINK_Result {
    ffi_guard(err_msg, || {
        let story = match unsafe { story_mut(story, err_msg) } {
            Ok(story) => story,
            Err(result) => return result,
        };
        let flow_name = match unsafe { read_cstr(flow_name, err_msg, "flow_name") } {
            Ok(flow_name) => flow_name,
            Err(result) => return result,
        };
        match story.story.remove_flow(flow_name) {
            Ok(_) => ok(),
            Err(e) => fail(err_msg, e.to_string()),
        }
    })
}

#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[no_mangle]
pub extern "C" fn bink_story_switch_to_default_flow(
    story: *mut BINK_Story,
    err_msg: *mut *mut c_char,
) -> BINK_Result {
    ffi_guard(err_msg, || {
        let story = match unsafe { story_mut(story, err_msg) } {
            Ok(story) => story,
            Err(result) => return result,
        };
        story.story.switch_to_default_flow();
        ok()
    })
}
