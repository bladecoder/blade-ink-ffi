use std::{os::raw::c_char, ptr};

use crate::{
    fail, ffi_guard, into_choices_ptr, into_story_ptr, into_tags_ptr, ok, read_cstr, story_mut,
    write_bool, write_cstring, write_ptr, write_usize, BINK_Choices, BINK_Result, BINK_Story,
    BINK_Tags, ChoicesHandle, StoryHandle, TagsHandle,
};

#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[no_mangle]
pub extern "C" fn bink_story_new(
    story: *mut *mut BINK_Story,
    json_string: *const c_char,
    err_msg: *mut *mut c_char,
) -> BINK_Result {
    ffi_guard(err_msg, || {
        if story.is_null() {
            return crate::BINK_Result::BINK_FAIL_NULL_POINTER;
        }
        unsafe {
            *story = ptr::null_mut();
        }

        let json = match unsafe { read_cstr(json_string, err_msg, "json_string") } {
            Ok(json) => json,
            Err(result) => return result,
        };

        match bladeink::story::Story::new(json) {
            Ok(s) => unsafe {
                write_ptr(
                    story,
                    into_story_ptr(StoryHandle { story: s }),
                    err_msg,
                    "story",
                )
            },
            Err(e) => fail(err_msg, e.to_string()),
        }
    })
}

#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[no_mangle]
pub extern "C" fn bink_story_free(story: *mut BINK_Story) {
    if !story.is_null() {
        unsafe {
            drop(Box::from_raw(story.cast::<StoryHandle>()));
        }
    }
}

#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[no_mangle]
pub extern "C" fn bink_story_can_continue(
    story: *mut BINK_Story,
    can_continue: *mut bool,
    err_msg: *mut *mut c_char,
) -> BINK_Result {
    ffi_guard(err_msg, || {
        let story = match unsafe { story_mut(story, err_msg) } {
            Ok(story) => story,
            Err(result) => return result,
        };
        unsafe {
            write_bool(
                can_continue,
                story.story.can_continue(),
                err_msg,
                "can_continue",
            )
        }
    })
}

#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[no_mangle]
pub extern "C" fn bink_story_cont(
    story: *mut BINK_Story,
    line: *mut *mut c_char,
    err_msg: *mut *mut c_char,
) -> BINK_Result {
    ffi_guard(err_msg, || {
        let story = match unsafe { story_mut(story, err_msg) } {
            Ok(story) => story,
            Err(result) => return result,
        };

        match story.story.cont() {
            Ok(l) => unsafe { write_cstring(line, l, err_msg, "line") },
            Err(e) => fail(err_msg, e.to_string()),
        }
    })
}

#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[no_mangle]
pub extern "C" fn bink_story_continue_maximally(
    story: *mut BINK_Story,
    lines: *mut *mut c_char,
    err_msg: *mut *mut c_char,
) -> BINK_Result {
    ffi_guard(err_msg, || {
        let story = match unsafe { story_mut(story, err_msg) } {
            Ok(story) => story,
            Err(result) => return result,
        };

        match story.story.continue_maximally() {
            Ok(l) => unsafe { write_cstring(lines, l, err_msg, "lines") },
            Err(e) => fail(err_msg, e.to_string()),
        }
    })
}

#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[no_mangle]
pub extern "C" fn bink_story_get_current_choices(
    story: *mut BINK_Story,
    choices: *mut *mut BINK_Choices,
    len: *mut usize,
    err_msg: *mut *mut c_char,
) -> BINK_Result {
    ffi_guard(err_msg, || {
        if choices.is_null() {
            return crate::BINK_Result::BINK_FAIL_NULL_POINTER;
        }
        unsafe {
            *choices = ptr::null_mut();
        }

        let story = match unsafe { story_mut(story, err_msg) } {
            Ok(story) => story,
            Err(result) => return result,
        };

        let result = story.story.get_current_choices();
        let result_len = result.len();
        let write_len = unsafe { write_usize(len, result_len, err_msg, "len") };
        if write_len != ok() {
            return write_len;
        }

        unsafe {
            write_ptr(
                choices,
                into_choices_ptr(ChoicesHandle { choices: result }),
                err_msg,
                "choices",
            )
        }
    })
}

#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[no_mangle]
pub extern "C" fn bink_story_choose_choice_index(
    story: *mut BINK_Story,
    choice_index: usize,
    err_msg: *mut *mut c_char,
) -> BINK_Result {
    ffi_guard(err_msg, || {
        let story = match unsafe { story_mut(story, err_msg) } {
            Ok(story) => story,
            Err(result) => return result,
        };

        match story.story.choose_choice_index(choice_index) {
            Ok(_) => ok(),
            Err(e) => fail(err_msg, e.to_string()),
        }
    })
}

#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[no_mangle]
pub extern "C" fn bink_story_get_current_tags(
    story: *mut BINK_Story,
    tags: *mut *mut BINK_Tags,
    len: *mut usize,
    err_msg: *mut *mut c_char,
) -> BINK_Result {
    ffi_guard(err_msg, || {
        if tags.is_null() {
            return crate::BINK_Result::BINK_FAIL_NULL_POINTER;
        }
        unsafe {
            *tags = ptr::null_mut();
        }

        let story = match unsafe { story_mut(story, err_msg) } {
            Ok(story) => story,
            Err(result) => return result,
        };

        match story.story.get_current_tags() {
            Ok(result) => {
                let result_len = result.len();
                let write_len = unsafe { write_usize(len, result_len, err_msg, "len") };
                if write_len != ok() {
                    return write_len;
                }
                unsafe {
                    write_ptr(
                        tags,
                        into_tags_ptr(TagsHandle { tags: result }),
                        err_msg,
                        "tags",
                    )
                }
            }
            Err(e) => fail(err_msg, e.to_string()),
        }
    })
}

#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[no_mangle]
pub extern "C" fn bink_story_choose_path_string(
    story: *mut BINK_Story,
    path: *const c_char,
    err_msg: *mut *mut c_char,
) -> BINK_Result {
    ffi_guard(err_msg, || {
        let story = match unsafe { story_mut(story, err_msg) } {
            Ok(story) => story,
            Err(result) => return result,
        };
        let path = match unsafe { read_cstr(path, err_msg, "path") } {
            Ok(path) => path,
            Err(result) => return result,
        };

        match story.story.choose_path_string(path, true, None) {
            Ok(_) => ok(),
            Err(e) => fail(err_msg, e.to_string()),
        }
    })
}

#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[no_mangle]
pub extern "C" fn bink_story_load_state(
    story: *mut BINK_Story,
    state: *const c_char,
    err_msg: *mut *mut c_char,
) -> BINK_Result {
    ffi_guard(err_msg, || {
        let story = match unsafe { story_mut(story, err_msg) } {
            Ok(story) => story,
            Err(result) => return result,
        };
        let state = match unsafe { read_cstr(state, err_msg, "state") } {
            Ok(state) => state,
            Err(result) => return result,
        };

        match story.story.load_state(state) {
            Ok(_) => ok(),
            Err(e) => fail(err_msg, e.to_string()),
        }
    })
}

#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[no_mangle]
pub extern "C" fn bink_story_save_state(
    story: *mut BINK_Story,
    state: *mut *mut c_char,
    err_msg: *mut *mut c_char,
) -> BINK_Result {
    ffi_guard(err_msg, || {
        let story = match unsafe { story_mut(story, err_msg) } {
            Ok(story) => story,
            Err(result) => return result,
        };

        match story.story.save_state() {
            Ok(s) => unsafe { write_cstring(state, s, err_msg, "state") },
            Err(e) => fail(err_msg, e.to_string()),
        }
    })
}
