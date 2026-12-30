/* SPDX-License-Identifier: MPL-2.0 */

/*
 * uui.dll: the components of universal-ui with a C interface.
 *
 * Answers. Every function answers 0 or more on success and a UUI_E_ number below 0 on failure. Out pointers are written
 * only on success. Null where a pointer is needed is an error; any other pointer has to be valid.
 *
 * Threads. A surface is of the thread that made it, which is the thread of its window. In another thread its number is not
 * known (UUI_E_SURFACE). uui_version, uui_last_error, uui_themes and uui_kinds may be called in any thread.
 *
 * Callback. It is called with nothing in use: it may change the surface, show a dialog with a message loop, or destroy
 * the surface. Nothing may be thrown through it.
 *
 * Text. UTF-16. A length below 0 means that it ends in zero. Functions that write a text answer its length without the
 * zero; when it does not fit with its zero in the room given, nothing is written: call again with more room.
 *
 * Items. Records separated by U+001E. The fields of a record are separated by U+001F, and those left out at the end are
 * empty:
 *   text, second line, text at the end (the shortcut of a menu entry), third line, id, level, icon, flags (UUI_ITEM_), width,
 *   and of a row of a list: words over it, name of a person whose initials it shows, icon and name of a button at its end
 * An item with a higher level belongs to the last one before it with a lower one: nodes of a tree, entries of a menu. In
 * a table each field of ITEMS is a cell. More than 100 levels, of items or of components, are UUI_E_ARGUMENT.
 *
 * Calling convention: cdecl, also in the callback.
 */

#ifndef UUI_H
#define UUI_H

#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/* The high half changes when something breaks, the low one when something is added. */
#define UUI_VERSION 0x00010004u

#define UUI_E_ARGUMENT (-1)
#define UUI_E_SURFACE (-2) /* no such surface in this thread, or its window was destroyed */
#define UUI_E_COMPONENT (-3)
#define UUI_E_PROPERTY (-4)
#define UUI_E_BUSY (-5)   /* called while the surface is painted or changed */
#define UUI_E_BROKEN (-6) /* the library failed; see uui_last_error */

#define UUI_NO_DATE INT32_MIN

typedef uint32_t UuiSurface;
typedef uint32_t UuiComponent; /* 0 is the surface itself */

/* ----- kinds ----- */

#define UUI_KIND_BUTTON 1u /* text, ICON, VARIANT 0 standard 1 filled 2 tonal 3 text 4 elevated 5 outlined, DEFAULT, BUTTON_SIZE, SQUARE, TOGGLE, CHECKED */
#define UUI_KIND_ICON_BUTTON 2u /* TEXT is the name, ICON, VARIANT 0 standard 1 filled 2 tonal 3 outlined, TOGGLE, CHECKED, BUTTON_SIZE, SQUARE, BUTTON_WIDTH */
#define UUI_KIND_FAB 3u /* TEXT, ICON; WRAP shows the text; FAB_COLOR, FAB_SIZE */
#define UUI_KIND_CHECK_BOX 4u /* TEXT, CHECKED (2 is partly on) */
#define UUI_KIND_RADIO_GROUP 5u /* ITEMS, SELECTED, HORIZONTAL */
#define UUI_KIND_SWITCH 6u /* TEXT, CHECKED */
#define UUI_KIND_SLIDER 7u /* MIN, MAX, STEP, PAGE, VALUE */
#define UUI_KIND_PROGRESS 8u /* VALUE in thousandths, BUSY, VARIANT 1 is a ring */
#define UUI_KIND_LABEL 9u /* TEXT, WRAP, ALIGN 0 start 1 centre 2 end, TEXT_ROLE, COLOR_ROLE, HEADING level */
#define UUI_KIND_BADGE 10u /* TEXT; without it, a dot */
#define UUI_KIND_DIVIDER 11u /* HORIZONTAL */
#define UUI_KIND_AVATAR 12u /* TEXT is the name */
#define UUI_KIND_TEXT_FIELD 13u /* TEXT, LABEL, PLACEHOLDER, HELPER, ERROR, PASSWORD, READ_ONLY, MAX_LENGTH, SELECTION, VARIANT 0 outlined 1 filled */
#define UUI_KIND_SEARCH_FIELD 14u /* TEXT, PLACEHOLDER */
#define UUI_KIND_TEXT_AREA 15u /* as the text field, with ROWS */
#define UUI_KIND_NUMBER_FIELD 16u /* MIN, MAX, STEP, PAGE, VALUE */
#define UUI_KIND_SELECT 17u /* ITEMS, SELECTED, OPEN */
#define UUI_KIND_COMBO_BOX 18u /* ITEMS, SELECTED, TEXT, RESTRICTED, OPEN */
#define UUI_KIND_CHIP 19u /* TEXT, ICON, TOGGLE, CHECKED, REMOVABLE, ELEVATED, PERSON; ITEMS is a menu at its end, in the place of the remove mark, and NAME is that of its mark */
#define UUI_KIND_CHIP_FIELD 20u /* ITEMS */
#define UUI_KIND_SEGMENTED 21u /* ITEMS, SELECTED, or SELECTION with MULTIPLE; BUTTON_SIZE, SQUARE, VARIANT as in the button but 0 is that of the theme and the others are one more */
#define UUI_KIND_LIST 22u /* ITEMS, SELECTED, or SELECTION with MULTIPLE, SEPARATORS, BORDERLESS, ROWS, ROW_SURFACES, ROW_MARK, MARK_AT_END. The button of a row is a COMMAND with the place of the row */
#define UUI_KIND_TABLE 23u /* COLUMNS, ITEMS with a cell in each field, SORT */
#define UUI_KIND_TREE 24u /* ITEMS with levels; SELECTED is the id */
#define UUI_KIND_TABS 25u /* ITEMS, SELECTED; BORDERLESS has no panel */
#define UUI_KIND_BREADCRUMB 26u /* ITEMS */
#define UUI_KIND_DATE_FIELD 27u /* VALUE, MIN, MAX in days since 1970-01-01, TODAY, VARIANT 0 y-m-d 1 d-m-y 2 m-d-y with the separator in PLACEHOLDER */
#define UUI_KIND_CALENDAR 28u /* VALUE, MIN, MAX, TODAY; ITEMS of both: the names of the 12 months and of the 7 weekdays from Monday */
#define UUI_KIND_MENU_BUTTON 29u /* TEXT, ITEMS with levels; TOGGLE shows only an icon */
#define UUI_KIND_MENU_BAR 30u /* ITEMS: level 0 is a title */
#define UUI_KIND_TOOL_BAR 31u /* ITEMS; SELECTION has the ones that are on */
#define UUI_KIND_STATUS_BAR 32u /* TEXT is the first field, ITEMS the others, RESIZABLE shows the grip */
#define UUI_KIND_SIDE_BAR 33u /* ITEMS, SELECTED, VARIANT 1 is a rail */
#define UUI_KIND_NAVIGATION_BAR 34u /* ITEMS, SELECTED */
#define UUI_KIND_TASK_PANE 35u /* ITEMS: level 0 is a group */
#define UUI_KIND_CARD 36u /* VARIANT 0 filled 1 elevated 2 outlined, CLICKABLE, PAD, GAP */
#define UUI_KIND_GROUP_BOX 37u /* TEXT, GAP */
#define UUI_KIND_EXPANDER 38u /* TEXT, OPEN */
#define UUI_KIND_COLUMN 39u /* PAD, GAP */
#define UUI_KIND_ROW 40u /* PAD, GAP */
#define UUI_KIND_SLOT 41u /* WIDTH, HEIGHT: room for content of the host, whose place uui_rect tells */
#define UUI_KIND_LOADING_INDICATOR 42u /* busy until it has a VALUE in thousandths; BUSY, VARIANT 1 is on a container, WIDTH. Only Material has a drawing for it: the others show their busy ring */

#define UUI_KIND_BUTTON_GROUP 43u /* ITEMS: one that can be checked stays on or off, SHOW_TEXT has its label beside the icon; SELECTION has those that are on; MULTIPLE 0 is one at a time; VARIANT as in the button, and tonal without it, BUTTON_SIZE, SQUARE */
#define UUI_KIND_SPLIT_BUTTON 44u /* TEXT, ICON, NAME of the second button, ITEMS with levels, VARIANT as in the button, BUTTON_SIZE */
#define UUI_KIND_CHIP_SET 46u /* ITEMS, SELECTED, or SELECTION with MULTIPLE; REQUIRED keeps one chosen; ELEVATED */
#define UUI_KIND_FAB_MENU 45u /* TEXT is the name, ICON, ITEMS: commands with an icon, FAB_COLOR, FAB_SIZE */

/* ----- properties: texts ----- */

#define UUI_TEXT 1u
#define UUI_NAME 2u /* what assistive technology says when the text does not */
#define UUI_LABEL 3u /* over a field or in it */
#define UUI_PLACEHOLDER 4u
#define UUI_HELPER 5u /* line below a field */
#define UUI_ERROR 6u /* the same, and the field is marked */
#define UUI_ITEMS 7u /* see "Items" */
#define UUI_COLUMNS 8u /* items, with width and flags */
#define UUI_SELECTION 9u /* numbers separated by U+001F: items, or the start and the end in a text */

/* ----- properties: numbers ----- */

#define UUI_ENABLED 32u
#define UUI_VISIBLE 33u
#define UUI_CHECKED 34u
#define UUI_VALUE 35u /* UUI_NO_DATE for no date */
#define UUI_MIN 36u
#define UUI_MAX 37u
#define UUI_STEP 38u
#define UUI_PAGE 39u
#define UUI_SELECTED 40u /* -1 is none */
#define UUI_VARIANT 41u
#define UUI_ICON 42u /* 0 is none */
#define UUI_DEFAULT 43u /* answers Enter in a dialog */
#define UUI_OPEN 44u
#define UUI_BUSY 45u
#define UUI_READ_ONLY 46u
#define UUI_PASSWORD 47u
#define UUI_REQUIRED 48u
#define UUI_MAX_LENGTH 49u
#define UUI_ROWS 50u
#define UUI_WIDTH 51u /* logical pixels, as all measures */
#define UUI_HEIGHT 52u
#define UUI_GROW 53u /* share of the free space in a column or a row */
#define UUI_MULTIPLE 54u
#define UUI_HORIZONTAL 55u
#define UUI_SEPARATORS 56u
#define UUI_BORDERLESS 57u
#define UUI_RESIZABLE 58u
#define UUI_TOGGLE 59u
#define UUI_REMOVABLE 60u
#define UUI_RESTRICTED 61u
#define UUI_TODAY 62u
#define UUI_TEXT_ROLE 63u
#define UUI_COLOR_ROLE 64u /* as uui_color */
#define UUI_WRAP 65u
#define UUI_ALIGN 66u
#define UUI_HEADING 67u
#define UUI_SORT 68u /* column from 1; negative is descending; 0 is none */
#define UUI_FOCUSED 69u /* it has the focus of the surface; writing 1 gives it */
#define UUI_GAP 70u
#define UUI_PAD 71u
#define UUI_CLICKABLE 72u
#define UUI_FIRST_WEEKDAY 73u /* 0 is Monday */
#define UUI_TOGGLED 74u /* item opened or closed last */
#define UUI_BUTTON_SIZE 75u /* 0 that of the theme, 1 extra small, 2 small, 3 medium, 4 large, 5 extra large */
#define UUI_SQUARE 76u /* square with rounded corners, where the theme has round buttons */
#define UUI_BUTTON_WIDTH 77u /* 0 the usual one, 1 narrow, 2 wide */
#define UUI_FAB_COLOR 78u /* 0 primary container, 1 secondary container, 2 tertiary container, 3 primary, 4 secondary, 5 tertiary */
#define UUI_FAB_SIZE 79u /* 0 the usual one, 1 medium, 2 large */
#define UUI_ELEVATED 80u
#define UUI_PERSON 81u /* its initials show */
#define UUI_ROW_SURFACES 82u /* each row on its own, over what is behind the list */
#define UUI_ROW_MARK 83u /* 0 none, 1 check box, 2 radio button, 3 switch */
#define UUI_MARK_AT_END 84u

/* ----- properties of the surface, component 0 ----- */

#define UUI_SURFACE_THEME 100u /* text: a name of uui_themes */
#define UUI_SURFACE_DARK 101u
#define UUI_SURFACE_ACCENT 102u /* 0x00RRGGBB; -1 is that of the theme */
#define UUI_SURFACE_SCALE 103u /* thousandths; a window follows its display */
#define UUI_SURFACE_BACKGROUND 104u /* 0x00RRGGBB behind the components; -1 is that of the theme */
#define UUI_SURFACE_ACTIVE 105u /* the window around is the active one */
#define UUI_SURFACE_INSET 106u /* margin around the components, for focus rings and shadows */
#define UUI_SURFACE_MOTION 107u /* whether things move: 0 no, 1 yes, 2 as the system says (the default) */
#define UUI_SURFACE_POPUP_OPEN 108u /* read only */
/* The side it starts from: 0 the left, 1 the right, as in Hebrew and Arabic, 2 as the window says (the default): the right when it has WS_EX_LAYOUTRTL,
 * which the surface then takes from it. Places are from the left all the same. */
#define UUI_SURFACE_DIRECTION 109u

/* ----- flags of an item ----- */

#define UUI_ITEM_DISABLED 1u
#define UUI_ITEM_SEPARATOR 2u /* a section title in a side bar */
#define UUI_ITEM_CHECKABLE 4u
#define UUI_ITEM_CHECKED 8u
#define UUI_ITEM_EXPANDED 16u
#define UUI_ITEM_STRONG 32u
#define UUI_ITEM_NOT_SORTABLE 64u
#define UUI_ITEM_ALIGN_END 128u
#define UUI_ITEM_ALIGN_CENTRE 256u
#define UUI_ITEM_SHOW_TEXT 512u /* of a tool with an icon */
#define UUI_ITEM_FOLDS 1024u    /* can be opened and closed */

/* ----- events ----- */

#define UUI_EVENT_CLICK 1u
#define UUI_EVENT_TOGGLE 2u  /* value: on or off */
#define UUI_EVENT_VALUE 3u   /* value: the number; the days of a date; the column sorted in a table */
#define UUI_EVENT_SELECT 4u  /* value: the item; the id in a tree */
#define UUI_EVENT_EDIT 5u    /* the text changed; a column was resized */
#define UUI_EVENT_OPEN 6u    /* value: open or closed */
#define UUI_EVENT_COMMAND 7u /* value: the id of the entry or of the tool */
#define UUI_EVENT_DISMISS 8u /* the remove mark of a chip; a menu closed */
#define UUI_EVENT_MOVED 9u /* the user carried an item to another place */
#define UUI_EVENT_DOUBLE_CLICK 10u /* two clicks on an item that they do not choose: its index */
#define UUI_EVENT_MENU 11u /* the menu of an item is asked for: its index, or -1 */

typedef struct UuiEvent {
    uint32_t size;
    UuiComponent component;
    uint32_t kind;
    int32_t value;
} UuiEvent;

typedef void(__cdecl *UuiCallback)(void *user, UuiSurface surface, const UuiEvent *event);

/* ----- surfaces ----- */

#define UUI_SURFACE_QUIET 1u /* for tests: the keys held meanwhile do not count */
#define UUI_SURFACE_MSAA 2u  /* accessibility by IAccessible only */
#define UUI_SURFACE_WHOLE 4u /* the window is all ours: popups stay in it, and Alt goes to the menu bar */
/* The window answers as the control of Windows that its first component takes the place of. A text field answers the messages of EDIT (WM_SETTEXT, WM_GETTEXT,
 * EM_...), a button and a check box those of BUTTON (BM_...), with the styles of the window; what happens is told to the window around by WM_COMMAND (EN_CHANGE,
 * BN_CLICKED...), and to the callback if there is one: uui_poll has nothing. The first component takes the text and the styles that the window has. Texts are ANSI
 * when the window is (IsWindowUnicode). The procedure of the class has to be DefWindowProc, and not that of the control. */
#define UUI_SURFACE_CLASSIC 8u

typedef struct UuiSurfaceOptions {
    uint32_t size; /* sizeof(UuiSurfaceOptions) */
    uint32_t flags;
    intptr_t hwnd;        /* HWND, or 0 for a surface that only measures */
    UuiCallback callback; /* null: the events wait for uui_poll, to be asked after every message */
    void *user;
} UuiSurfaceOptions;

uint32_t __cdecl uui_version(void);
int32_t __cdecl uui_last_error(uint16_t *text, int32_t room);
/* Items: name, name to show, 1 when there is a dark version plus 2 when it takes an accent. */
int32_t __cdecl uui_themes(uint16_t *text, int32_t room);
/* Items: name, number. */
int32_t __cdecl uui_kinds(uint16_t *text, int32_t room);

int32_t __cdecl uui_surface_create(const UuiSurfaceOptions *options, UuiSurface *surface);
int32_t __cdecl uui_surface_destroy(UuiSurface surface);
/* Every message of the window goes here first. 1: `answer` is the result; 0: the message goes on. */
int32_t __cdecl uui_surface_message(UuiSurface surface, intptr_t hwnd, uint32_t message, uintptr_t wparam, intptr_t lparam, intptr_t *answer);

/* Answers the new component. */
int32_t __cdecl uui_component_create(UuiSurface surface, UuiComponent parent, uint32_t kind);
int32_t __cdecl uui_component_destroy(UuiSurface surface, UuiComponent component);

int32_t __cdecl uui_set_int(UuiSurface surface, UuiComponent component, uint32_t property, int32_t value);
int32_t __cdecl uui_get_int(UuiSurface surface, UuiComponent component, uint32_t property, int32_t *value);
int32_t __cdecl uui_set_text(UuiSurface surface, UuiComponent component, uint32_t property, const uint16_t *text, int32_t length);
int32_t __cdecl uui_get_text(UuiSurface surface, UuiComponent component, uint32_t property, uint16_t *text, int32_t room);
/* A token of docs/tokens.md: "12px", "#6750A4", "500"; null gives the theme's value back. 1 when a theme in use has it. */
/* The sorts of movement are tokens too, each "auto", "on" or "off", in every theme: "uui.motion.ripple", ".state", ".toggle",
   ".selection", ".shape", ".open", ".expand", ".label", ".progress", ".scroll", ".caret". Auto follows UUI_SURFACE_MOTION, which
   is "uui.motion". They stay when the theme changes. */
int32_t __cdecl uui_set_token(UuiSurface surface, const uint16_t *name, const uint16_t *value);

/* Size it wants, in display pixels: width, height. A limit of 0 is none. */
int32_t __cdecl uui_measure(UuiSurface surface, UuiComponent component, int32_t max_width, int32_t max_height, int32_t size[2]);
/* Place in the window, in display pixels: left, top, right, bottom. */
int32_t __cdecl uui_rect(UuiSurface surface, UuiComponent component, int32_t rect[4]);
/* 0x00RRGGBB. Roles: 0 window, 1 backdrop, 2 view, 3 text, 4 dim text, 5 placeholder, 6 disabled text, 7 accent, 8 on
 * accent, 9 link, 10 line, 11 selection, 12 on selection, 13 error, 14 on error, 15 side bar, 16 inverse link. */
int32_t __cdecl uui_color(UuiSurface surface, uint32_t role);
int32_t __cdecl uui_pixel(UuiSurface surface, int32_t x, int32_t y);

/* Tab inside the surface: 1 when the focus stayed in it, 0 when it goes on to the next control. */
int32_t __cdecl uui_tab(UuiSurface surface, int32_t back);
/* The keyboard came by Tab: to the first component, or to the last one. */
int32_t __cdecl uui_enter(UuiSurface surface, int32_t back);
/* Opens a menu at a point of the window; the choice comes as a command of component 0. */
int32_t __cdecl uui_menu(UuiSurface surface, const uint16_t *items, int32_t length, const uint16_t *name, int32_t x, int32_t y);
/* The handles of the popups on the screen; answers how many there are. */
int32_t __cdecl uui_popups(UuiSurface surface, intptr_t *handles, int32_t room);
/* 1 when there was an event. */
int32_t __cdecl uui_poll(UuiSurface surface, UuiEvent *event);

#ifdef __cplusplus
}
#endif

#endif
