/* Purple-lib API version 1, for C++ (and C) Forge plugins (see ../../API.md).
 * Copyright (c) 2026 PurplefinNeptuna, MIT license.
 */
#ifndef PURPLELIB_H
#define PURPLELIB_H

#include <stdbool.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

#define PURPLELIB_API_VERSION 1u

/* The game's language byte, as the callbacks receive it; anything else is English. */
enum {
    PURPLELIB_FRENCH = 2,
    PURPLELIB_SPANISH = 3,
    PURPLELIB_GERMAN = 4,
    PURPLELIB_ITALIAN = 5,
    PURPLELIB_CHINESE_TRADITIONAL = 7,
    PURPLELIB_CHINESE_SIMPLIFIED = 8,
};

typedef struct {
    const char *name;
    const char *help;          /* or NULL */
    const char *const *labels;
    uint32_t label_count;      /* 2..16 */
} PurpleLibOptionRow;

typedef struct {
    uint32_t size;             /* sizeof(PurpleLibOptions) */
    void *context;
    const char *(*title)(void *context, uint32_t language);
    uint32_t row_count;        /* 1..22 */
    bool (*row)(void *context, uint32_t language, uint32_t index, PurpleLibOptionRow *out);
    uint32_t (*get)(void *context, uint32_t index);
    void (*set)(void *context, uint32_t index, uint32_t value);
    void (*closed)(void *context);   /* optional */
} PurpleLibOptions;

typedef struct {
    uint32_t size;             /* sizeof(PurpleLibHelp) */
    void *context;
    uint32_t category;         /* 1..18 */
    uint32_t page_count;       /* 1..16 */
    const char *(*title)(void *context, uint32_t language);
    const char *(*page)(void *context, uint32_t language, uint32_t index);
    void (*open)(void *context);     /* optional */
} PurpleLibHelp;

#if defined(__arm__) && defined(__cplusplus)
static_assert(sizeof(PurpleLibOptions) == 32, "Purple-lib API 1 record size");
static_assert(sizeof(PurpleLibHelp) == 28, "Purple-lib API 1 record size");
#elif defined(__arm__)
_Static_assert(sizeof(PurpleLibOptions) == 32, "Purple-lib API 1 record size");
_Static_assert(sizeof(PurpleLibHelp) == 28, "Purple-lib API 1 record size");
#endif

typedef uint32_t (*PurpleLibVersionFn)(void);
typedef bool (*PurpleLibAddOptionsFn)(const PurpleLibOptions *options);
typedef bool (*PurpleLibAddHelpFn)(const PurpleLibHelp *help);

#ifdef __cplusplus
}
#endif

#endif
