#include <stddef.h>
#include <stdio.h>
#include <stdlib.h>
#include <stdint.h>
#include <stdbool.h>
#include <string.h>
#include <bink.h>
#include "common.h"

void choose_path_string_test()
{
    uint32_t ret = BINK_OK;
    BINK_Story *story = NULL;
    char *err_msg = NULL;

    char *json_string = read_json_file("./inkfiles/runtime/jump-stitch.ink.json");
    if (json_string == NULL)
        exit(EXIT_FAILURE);

    ret = bink_story_new(&story, json_string, &err_msg);
    check_ret(ret, story, err_msg);
    free(json_string);

    ret = bink_story_choose_path_string(story, "two.sthree", &err_msg);
    check_ret(ret, story, err_msg);
    assert_cont(story, "Two.3");

    ret = bink_story_choose_path_string(story, "one.stwo", &err_msg);
    check_ret(ret, story, err_msg);
    assert_cont(story, "One.2");

    bink_story_free(story);
}

void set_get_var_test()
{
    int ret = BINK_OK;
    BINK_Story *story = NULL;
    char *err_msg = NULL;
    char *lines = NULL;

    char *json_string = read_json_file("./inkfiles/runtime/set-get-variables.ink.json");
    if (json_string == NULL)
        exit(EXIT_FAILURE);

    ret = bink_story_new(&story, json_string, &err_msg);
    check_ret(ret, story, err_msg);
    free(json_string);

    ret = bink_story_continue_maximally(story, &lines, &err_msg);
    check_ret(ret, story, err_msg);
    puts(lines);
    bink_cstring_free(lines);

    BINK_Value *v = NULL;
    ret = bink_var_get(story, "x", &v, &err_msg);
    check_ret(ret, story, err_msg);
    int x = 0;
    ret = bink_value_get_int(v, &x, &err_msg);
    check_ret(ret, story, err_msg);
    printf("x=%d\n", x);

    if (x != 10)
    {
        puts("Set/Get var test failed.\n");
        finish(EXIT_FAILURE, story, NULL);
    }
    bink_value_free(v);

    ret = bink_value_new_int(15, &v, &err_msg);
    check_ret(ret, story, err_msg);
    ret = bink_var_set(story, "x", v, &err_msg);
    check_ret(ret, story, err_msg);
    bink_value_free(v);

    ret = bink_var_get(story, "x", &v, &err_msg);
    check_ret(ret, story, err_msg);
    ret = bink_value_get_int(v, &x, &err_msg);
    check_ret(ret, story, err_msg);
    printf("x=%d\n", x);
    bink_value_free(v);

    if (x != 15)
    {
        puts("Set/Get var test failed.\n");
        finish(EXIT_FAILURE, story, NULL);
    }

    bink_story_free(story);
}

void var_callback(const char *variable_name, const BINK_Value *new_value, void *user_data)
{
    char *err_msg = NULL;
    int val = 0;

    int ret = bink_value_get_int(new_value, &val, &err_msg);
    check_ret(ret, NULL, err_msg);

    printf("callback: %s=%d\n", variable_name, val);

    if (*(int *)user_data != 10 || val != 5)
    {
        puts("Observe variable test failed.\n");
        exit(EXIT_FAILURE);
    }

    *(int *)user_data = 15;
}

void observe_variable_test()
{
    int ret = BINK_OK;
    BINK_Story *story = NULL;
    char *err_msg = NULL;
    char *lines = NULL;
    int user_data = 10;

    char *json_string = read_json_file("./inkfiles/runtime/variable-observers.ink.json");
    if (json_string == NULL)
        exit(EXIT_FAILURE);

    ret = bink_story_new(&story, json_string, &err_msg);
    free(json_string);
    check_ret(ret, story, err_msg);
    bink_observe_variable(story, "x", &var_callback, &user_data, &err_msg);

    ret = bink_story_continue_maximally(story, &lines, &err_msg);
    check_ret(ret, story, err_msg);
    puts(lines);
    bink_cstring_free(lines);

    if (user_data != 15)
    {
        puts("Observe variable test failed: User data not updated\n");
        exit(EXIT_FAILURE);
    }
}

BINK_Value *fun_callback(const char *func_name, const BINK_FunArgs *args, void *user_data)
{
    (void)user_data;

    char *err_msg = NULL;
    BINK_Value *value1 = NULL;
    BINK_Value *value2 = NULL;
    size_t count = 0;
    int x = 0;
    int y = 0;

    int ret = bink_fun_args_count(args, &count, &err_msg);
    check_ret(ret, NULL, err_msg);
    if (count != 2)
    {
        puts("External function test failed: argument count not expected\n");
        exit(EXIT_FAILURE);
    }

    ret = bink_fun_args_get(args, 99, &value1, &err_msg);
    if (ret != BINK_FAIL)
    {
        puts("External function test failed: invalid argument index did not fail\n");
        exit(EXIT_FAILURE);
    }
    bink_cstring_free(err_msg);
    err_msg = NULL;

    ret = bink_fun_args_get(args, 0, &value1, &err_msg);
    check_ret(ret, NULL, err_msg);
    ret = bink_fun_args_get(args, 1, &value2, &err_msg);
    check_ret(ret, NULL, err_msg);

    ret = bink_value_get_int(value1, &x, &err_msg);
    check_ret(ret, NULL, err_msg);
    ret = bink_value_get_int(value2, &y, &err_msg);
    check_ret(ret, NULL, err_msg);
    bink_value_free(value1);
    bink_value_free(value2);

    printf("Calling  %s, ret=%d\n", func_name, x - y);

    if (x - y != -1)
    {
        puts("External function test failed.\n");
        exit(EXIT_FAILURE);
    }

    BINK_Value *result = NULL;
    ret = bink_value_new_int(x - y, &result, &err_msg);
    check_ret(ret, NULL, err_msg);

    return result;
}

void external_function_test()
{
    int ret = BINK_OK;
    BINK_Story *story = NULL;
    char *err_msg = NULL;
    char *lines = NULL;
    int user_data = 10;

    char *json_string = read_json_file("./inkfiles/runtime/external-function-2-arg.ink.json");
    if (json_string == NULL)
        exit(EXIT_FAILURE);

    ret = bink_story_new(&story, json_string, &err_msg);
    free(json_string);
    check_ret(ret, story, err_msg);

    ret = bink_bind_external_function(story, "externalFunction", NULL, &user_data, &err_msg);
    if (ret != BINK_FAIL_NULL_POINTER)
    {
        puts("External function test failed: NULL callback did not fail\n");
        finish(EXIT_FAILURE, story, err_msg);
    }
    bink_cstring_free(err_msg);
    err_msg = NULL;

    ret = bink_bind_external_function(story, "externalFunction", &fun_callback, &user_data, &err_msg);
    check_ret(ret, story, err_msg);

    ret = bink_story_continue_maximally(story, &lines, &err_msg);
    check_ret(ret, story, err_msg);
    puts(lines);

    if (strcmp(lines, "The value is -1.\n") != 0)
    {
        puts("External function test failed: Return valued not expected\n");
        finish(EXIT_FAILURE, NULL, NULL);
    }

    bink_cstring_free(lines);
}

void load_save_test()
{
    int ret = BINK_OK;
    BINK_Story *story = NULL;
    char *err_msg = NULL;
    char *lines = NULL;
    char *save_string = NULL;

    char *json_string = read_json_file("./inkfiles/runtime/load-save.ink.json");
    if (json_string == NULL)
        exit(EXIT_FAILURE);

    ret = bink_story_new(&story, json_string, &err_msg);
    check_ret(ret, story, err_msg);

    // Continue to get all initial text
    ret = bink_story_continue_maximally(story, &lines, &err_msg);
    check_ret(ret, story, err_msg);

    // Check first line
    if (strcmp(lines, "We arrived into London at 9.45pm exactly.\n") != 0)
    {
        printf("Expected: 'We arrived into London at 9.45pm exactly.\\n', got: '%s'\n", lines);
        finish(EXIT_FAILURE, story, err_msg);
    }
    bink_cstring_free(lines);

    // Save the game state
    ret = bink_story_save_state(story, &save_string, &err_msg);
    check_ret(ret, story, err_msg);

    printf("Save state: %s\n", save_string);

    // Free the current story and create a new one
    bink_story_free(story);
    story = NULL;

    ret = bink_story_new(&story, json_string, &err_msg);
    check_ret(ret, story, err_msg);
    free(json_string);

    // Load the saved state
    ret = bink_story_load_state(story, save_string, &err_msg);
    check_ret(ret, story, err_msg);
    bink_cstring_free(save_string);

    // Choose first choice
    ret = bink_story_choose_choice_index(story, 0, &err_msg);
    check_ret(ret, story, err_msg);

    // Continue to get the next text
    ret = bink_story_continue_maximally(story, &lines, &err_msg);
    check_ret(ret, story, err_msg);

    // The text should contain both lines we expect
    if (strstr(lines, "\"There is not a moment to lose!\" I declared.") == NULL)
    {
        printf("Expected text containing '\"There is not a moment to lose!\" I declared.' not found in: '%s'\n", lines);
        finish(EXIT_FAILURE, story, err_msg);
    }

    if (strstr(lines, "We hurried home to Savile Row as fast as we could.") == NULL)
    {
        printf("Expected text containing 'We hurried home to Savile Row as fast as we could.' not found in: '%s'\n", lines);
        finish(EXIT_FAILURE, story, err_msg);
    }

    bink_cstring_free(lines);

    // Check that we are at the end
    bool can_continue = false;
    ret = bink_story_can_continue(story, &can_continue, &err_msg);
    check_ret(ret, story, err_msg);

    if (can_continue)
    {
        puts("Story should not be able to continue at this point\n");
        finish(EXIT_FAILURE, story, err_msg);
    }

    // Check that there are no more choices
    BINK_Choices *choices = NULL;
    size_t choice_count = 0;
    ret = bink_story_get_current_choices(story, &choices, &choice_count, &err_msg);
    check_ret(ret, story, err_msg);

    if (choice_count != 0)
    {
        printf("Expected 0 choices, got %zu\n", choice_count);
        bink_choices_free(choices);
        finish(EXIT_FAILURE, story, err_msg);
    }

    bink_choices_free(choices);
    bink_story_free(story);
}

void ffi_safety_test()
{
    int ret = BINK_OK;
    BINK_Story *story = NULL;
    BINK_Value *value = NULL;
    char *err_msg = NULL;
    bool can_continue = true;

    ret = bink_story_new(NULL, "{}", &err_msg);
    if (ret != BINK_FAIL_NULL_POINTER)
    {
        puts("Expected NULL story output to fail.\n");
        exit(EXIT_FAILURE);
    }
    bink_cstring_free(err_msg);
    err_msg = NULL;

    char invalid_utf8[] = {'{', (char)0xff, '}', '\0'};
    ret = bink_story_new(&story, invalid_utf8, &err_msg);
    if (ret != BINK_FAIL_INVALID_UTF8 || story != NULL)
    {
        puts("Expected invalid UTF-8 story JSON to fail.\n");
        exit(EXIT_FAILURE);
    }
    bink_cstring_free(err_msg);
    err_msg = NULL;

    ret = bink_story_can_continue(NULL, &can_continue, &err_msg);
    if (ret != BINK_FAIL_NULL_POINTER)
    {
        puts("Expected NULL story to fail.\n");
        exit(EXIT_FAILURE);
    }
    bink_cstring_free(err_msg);
    err_msg = NULL;

    ret = bink_value_new_string(NULL, &value, &err_msg);
    if (ret != BINK_FAIL_NULL_POINTER || value != NULL)
    {
        puts("Expected NULL string value to fail.\n");
        exit(EXIT_FAILURE);
    }
    bink_cstring_free(err_msg);
    err_msg = NULL;

    ret = bink_value_new_int(7, NULL, &err_msg);
    if (ret != BINK_FAIL_NULL_POINTER)
    {
        puts("Expected NULL value output to fail.\n");
        exit(EXIT_FAILURE);
    }
    bink_cstring_free(err_msg);

    puts("FFI safety tests ok.\n");
}

int main(void)
{
    choose_path_string_test();
    set_get_var_test();
    observe_variable_test();
    external_function_test();
    load_save_test();
    ffi_safety_test();

    puts("RT tests ok.\n");
}
