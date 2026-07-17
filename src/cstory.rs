use std::{os::raw::c_char, ptr};

use crate::{
    fail, ffi_guard, into_choices_ptr, into_story_ptr, into_tags_ptr, into_value_ptr,
    new_story_handle, ok, read_cstr, story_mut, value_array_ref, write_bool, write_cstring,
    write_ptr, write_usize, BINK_Choices, BINK_Result, BINK_Story, BINK_Tags, BINK_Value,
    BINK_ValueArray, ChoicesHandle, StoryHandle, TagsHandle, ValueHandle,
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
                write_ptr(story, into_story_ptr(new_story_handle(s)), err_msg, "story")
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
pub extern "C" fn bink_story_continue_async(
    story: *mut BINK_Story,
    millisecs_limit_async: f32,
    is_complete: *mut bool,
    err_msg: *mut *mut c_char,
) -> BINK_Result {
    ffi_guard(err_msg, || {
        if is_complete.is_null() {
            return fail(err_msg, "is_complete output must not be NULL.");
        }
        if millisecs_limit_async < 0.0 {
            return fail(err_msg, "millisecs_limit_async must not be negative.");
        }
        let story = match unsafe { story_mut(story, err_msg) } {
            Ok(story) => story,
            Err(result) => return result,
        };
        match story.story.continue_async(millisecs_limit_async) {
            Ok(_) => {
                unsafe { *is_complete = !story.story.is_async_continue_active() };
                ok()
            }
            Err(e) => fail(err_msg, e.to_string()),
        }
    })
}

#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[no_mangle]
pub extern "C" fn bink_story_get_current_text(
    story: *mut BINK_Story,
    text: *mut *mut c_char,
    err_msg: *mut *mut c_char,
) -> BINK_Result {
    ffi_guard(err_msg, || {
        let story = match unsafe { story_mut(story, err_msg) } {
            Ok(story) => story,
            Err(result) => return result,
        };
        match story.story.get_current_text() {
            Ok(value) => unsafe { write_cstring(text, value, err_msg, "text") },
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
pub extern "C" fn bink_story_get_global_tags(
    story: *mut BINK_Story,
    tags: *mut *mut BINK_Tags,
    len: *mut usize,
    err_msg: *mut *mut c_char,
) -> BINK_Result {
    ffi_guard(err_msg, || {
        if tags.is_null() {
            return fail(err_msg, "tags output must not be NULL.");
        }
        unsafe { *tags = ptr::null_mut() };
        let story = match unsafe { story_mut(story, err_msg) } {
            Ok(story) => story,
            Err(result) => return result,
        };
        match story.story.get_global_tags() {
            Ok(result) => {
                let status = unsafe { write_usize(len, result.len(), err_msg, "len") };
                if status != ok() {
                    return status;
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
pub extern "C" fn bink_story_get_tags_for_content_at_path(
    story: *mut BINK_Story,
    path: *const c_char,
    tags: *mut *mut BINK_Tags,
    len: *mut usize,
    err_msg: *mut *mut c_char,
) -> BINK_Result {
    ffi_guard(err_msg, || {
        if tags.is_null() {
            return fail(err_msg, "tags output must not be NULL.");
        }
        unsafe { *tags = ptr::null_mut() };
        let story = match unsafe { story_mut(story, err_msg) } {
            Ok(story) => story,
            Err(result) => return result,
        };
        let path = match unsafe { read_cstr(path, err_msg, "path") } {
            Ok(path) => path,
            Err(result) => return result,
        };
        match story.story.tags_for_content_at_path(path) {
            Ok(result) => {
                let status = unsafe { write_usize(len, result.len(), err_msg, "len") };
                if status != ok() {
                    return status;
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
pub extern "C" fn bink_story_choose_path_string_with_args(
    story: *mut BINK_Story,
    path: *const c_char,
    reset_call_stack: bool,
    args: *const BINK_ValueArray,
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
        let args = if args.is_null() {
            None
        } else {
            match unsafe { value_array_ref(args, err_msg) } {
                Ok(args) => Some(&args.values),
                Err(result) => return result,
            }
        };

        match story.story.choose_path_string(path, reset_call_stack, args) {
            Ok(_) => ok(),
            Err(e) => fail(err_msg, e.to_string()),
        }
    })
}

#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[no_mangle]
pub extern "C" fn bink_story_evaluate_function(
    story: *mut BINK_Story,
    func_name: *const c_char,
    args: *const BINK_ValueArray,
    return_value: *mut *mut BINK_Value,
    text_output: *mut *mut c_char,
    err_msg: *mut *mut c_char,
) -> BINK_Result {
    ffi_guard(err_msg, || {
        if return_value.is_null() {
            return crate::fail(err_msg, "return_value output must not be NULL.");
        }
        if text_output.is_null() {
            return crate::fail(err_msg, "text_output output must not be NULL.");
        }
        unsafe { *return_value = ptr::null_mut() };
        unsafe { *text_output = ptr::null_mut() };

        let story = match unsafe { story_mut(story, err_msg) } {
            Ok(story) => story,
            Err(result) => return result,
        };
        let func_name = match unsafe { read_cstr(func_name, err_msg, "func_name") } {
            Ok(func_name) => func_name,
            Err(result) => return result,
        };
        let args = if args.is_null() {
            None
        } else {
            match unsafe { value_array_ref(args, err_msg) } {
                Ok(args) => Some(&args.values),
                Err(result) => return result,
            }
        };
        let mut output = String::new();
        let evaluated = match story.story.evaluate_function(func_name, args, &mut output) {
            Ok(result) => result,
            Err(e) => return fail(err_msg, e.to_string()),
        };
        let result = unsafe { write_cstring(text_output, output, err_msg, "text_output") };
        if result != ok() {
            return result;
        }
        if let Some(value) = evaluated {
            unsafe {
                *return_value = into_value_ptr(ValueHandle { value });
            }
        }
        ok()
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

#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[no_mangle]
pub extern "C" fn bink_story_reset_state(
    story: *mut BINK_Story,
    err_msg: *mut *mut c_char,
) -> BINK_Result {
    ffi_guard(err_msg, || {
        let story = match unsafe { story_mut(story, err_msg) } {
            Ok(story) => story,
            Err(result) => return result,
        };
        match story.story.reset_state() {
            Ok(_) => ok(),
            Err(e) => fail(err_msg, e.to_string()),
        }
    })
}

#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[no_mangle]
pub extern "C" fn bink_story_get_visit_count_at_path_string(
    story: *mut BINK_Story,
    path: *const c_char,
    count: *mut i32,
    err_msg: *mut *mut c_char,
) -> BINK_Result {
    ffi_guard(err_msg, || {
        if count.is_null() {
            return crate::fail(err_msg, "count output must not be NULL.");
        }
        let story = match unsafe { story_mut(story, err_msg) } {
            Ok(story) => story,
            Err(result) => return result,
        };
        let path = match unsafe { read_cstr(path, err_msg, "path") } {
            Ok(path) => path,
            Err(result) => return result,
        };
        match story.story.get_visit_count_at_path_string(path) {
            Ok(value) => {
                unsafe { *count = value };
                ok()
            }
            Err(e) => fail(err_msg, e.to_string()),
        }
    })
}

#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[no_mangle]
pub extern "C" fn bink_story_get_current_path(
    story: *mut BINK_Story,
    path: *mut *mut c_char,
    err_msg: *mut *mut c_char,
) -> BINK_Result {
    ffi_guard(err_msg, || {
        let story = match unsafe { story_mut(story, err_msg) } {
            Ok(story) => story,
            Err(result) => return result,
        };
        match story.story.get_current_path() {
            Some(value) => unsafe { write_cstring(path, value, err_msg, "path") },
            None => unsafe { write_cstring(path, "", err_msg, "path") },
        }
    })
}

#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[no_mangle]
pub extern "C" fn bink_story_build_string_of_hierarchy(
    story: *mut BINK_Story,
    hierarchy: *mut *mut c_char,
    err_msg: *mut *mut c_char,
) -> BINK_Result {
    ffi_guard(err_msg, || {
        let story = match unsafe { story_mut(story, err_msg) } {
            Ok(story) => story,
            Err(result) => return result,
        };
        unsafe {
            write_cstring(
                hierarchy,
                story.story.build_string_of_hierarchy(),
                err_msg,
                "hierarchy",
            )
        }
    })
}
