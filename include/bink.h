#ifndef _LIBBINK_H_
#define _LIBBINK_H_

#ifdef __cplusplus
extern "C"
{
#endif

#include <stdint.h>
#include <stdbool.h>
#include <stddef.h>

#define BINK_OK 0
#define BINK_FAIL 1
#define BINK_FAIL_NULL_POINTER 2

    typedef void BINK_Story;
    typedef void BINK_Choices;
    typedef void BINK_Tags;
    typedef void BINK_Value;
    typedef void BINK_FunArgs;

    int bink_story_new(BINK_Story **story, char *json_string, char **err_msg);
    void bink_story_free(BINK_Story *story);
    int bink_story_can_continue(BINK_Story *story, bool *can_continue);
    int bink_story_cont(BINK_Story *story, char **line, char **err_msg);
    int bink_story_continue_maximally(BINK_Story *story, char **lines, char **err_msg);
    int bink_story_get_current_choices(BINK_Story *story, BINK_Choices **choices, size_t *len);
    int bink_story_choose_choice_index(BINK_Story *story, size_t choice_index, char **err_msg);
    int bink_story_get_current_tags(BINK_Story *story, BINK_Tags **tags, size_t *len);
    int bink_story_choose_path_string(BINK_Story *story, char *path, char **err_msg);
    int bink_story_save_state(BINK_Story *story, char **state, char **err_msg);
    int bink_story_load_state(BINK_Story *story, char *state, char **err_msg);

    void bink_choices_free(BINK_Choices *choices);
    int bink_choices_get_text(BINK_Choices *choices, size_t idx, char **text);

    void bink_tags_free(BINK_Tags *tags);
    int bink_tags_get(BINK_Tags *tags, size_t idx, char **tag);

    void bink_cstring_free(char *cstring);

    BINK_Value *bink_value_new_bool(bool value);
    BINK_Value *bink_value_new_int(int value);
    BINK_Value *bink_value_new_float(float value);
    BINK_Value *bink_value_new_string(char *value);

    int bink_value_get_bool(BINK_Value *value, bool *result, char **err_msg);
    int bink_value_get_int(BINK_Value *value, int *result, char **err_msg);
    int bink_value_get_float(BINK_Value *value, float *result, char **err_msg);
    int bink_value_get_string(BINK_Value *value, char **result, char **err_msg);

    void bink_value_free(BINK_Value *value);

    int bink_var_get(BINK_Story *story, char *name, BINK_Value **value, char **err_msg);
    int bink_var_set(BINK_Story *story, char *name, BINK_Value *value, char **err_msg);

    int bink_observe_variable(BINK_Story *story, char *variable_name, void (*callback)(char *variable_name, void *user_data, BINK_Value *new_value), void *user_data, char **err_msg);

    int bink_bind_external_function(BINK_Story *story, char *func_name, BINK_Value *(*callback)(char *func_name, BINK_FunArgs *args, void *user_data), void *user_data, char **err_msg);
    int bink_unbind_external_function(BINK_Story *story, char *func_name, char **err_msg);

    size_t bink_fun_args_count(BINK_FunArgs *args);
    int bink_fun_args_get(BINK_FunArgs *args, size_t idx, BINK_Value **value, char **err_msg);



#ifdef __cplusplus
} /* extern "C" */
#endif

#endif /* End of _LIBBINK_H_ */
