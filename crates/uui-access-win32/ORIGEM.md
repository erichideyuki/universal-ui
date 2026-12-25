# uui-access-win32: origin of the choices

Licence: MPL-2.0. No code of a screen reader, of another provider or of another library was read or used. `learn.microsoft.com`
is shortened to `learn`; "read" is the date on which the page was read for this crate.

| what | source |
|---|---|
| Interfaces, their identifiers, the order of the methods, enumerations and numbers of properties, patterns, events and control types | the published headers of the Windows SDK 10.0.26100.0: `UIAutomationCore.idl`, `UIAutomationClient.h`, `UIAutomationCoreApi.h`, `oleacc.idl`, `WinUser.h`, `oaidl.idl` |
| Answer to `WM_GETOBJECT`; only 32 bits of the object id count; no answer before the window is ready or after it is closing | learn, `windows/win32/winauto/wm-getobject` (read 2026-12-22) |
| `wParam` and `lParam` go as they came; the call with null when the window is destroyed | learn, `windows/win32/api/uiautomationcoreapi/nf-uiautomationcoreapi-uiareturnrawelementprovider` (read 2026-12-22) |
| The provider also answers `OBJID_CLIENT` and positive object ids, and MSAA clients then get the same tree and events | measured here on Windows 11 (10.0.26300) with `poc/leitor/test`, 2026-12-22: without it an MSAA client saw one object |
| The root says that it is a window and has the Window pattern | measured, same place: a window without `WS_CAPTION` was given as a pane. The page of `UiaRaiseNotificationEvent` asks for the pattern in windows with `WS_POPUP` |
| Runtime id: none for the root, `UiaAppendRuntimeId` and a unique value for the others | learn, `.../uiautomationcore/nf-uiautomationcore-irawelementproviderfragment-getruntimeid` (read 2026-12-22) |
| Events only while `UiaClientsAreListening` | learn, `.../uiautomationcoreapi/nf-uiautomationcoreapi-uiaclientsarelistening` (read 2026-12-22) |
| Patterns of each control type | learn, `windows/win32/winauto/uiauto-controlpatternmapping` (read 2026-12-22) |
| Control type of each role | W3C Core Accessibility API Mappings 1.2, UI Automation rows (`https://www.w3.org/TR/core-aam-1.2/`, read in part on 2026-12-22). Different on purpose: a dialog is a Window, a status bar that announces nothing is a StatusBar, a radio group is a Group, a column header is a HeaderItem (the control type UI Automation has for the header cell of a table; Core-AAM gives DataItem) |
| AriaRole and the names in AriaProperties | the same mappings. Different on purpose: a switch has the role `button` (below) |
| Format of AriaProperties: `name=value` separated by `;`, with a backslash only before `=`, `;` and another backslash | learn, `windows/win32/winauto/uiauto-automation-element-propids` (read 2026-12-23), and `uiauto-ariaspecification`, which it names (read in the review of the same work) |
| A switch has AriaRole `button` | measured on 2026-12-22 with NVDA 2025.3.3 and `tools/nvda`, part `switches`: with AriaRole `switch` the change of state of the Toggle pattern was not spoken, and the control was called "button checked"; an ordinary toggle button was spoken "toggle button pressed" / "not pressed". What NVDA says of a switch with AriaRole `button` is not measured yet |
| The items of a tree are inside the item they belong to, by their level | measured on 2026-12-22 with the same NVDA: it said level 1 for every item of a flat tree, although the Level property was right. MSAA keeps them in one row (below) |
| `ElementSelected` when one item is left chosen, `ElementAddedToSelection` and `ElementRemovedFromSelection` otherwise | learn, `windows/win32/winauto/uiauto-implementingselectionitem` (read 2026-12-23) |
| The value of a password is an error, `E_ACCESSDENIED` | for UI Automation, learn, `windows/win32/winauto/uiauto-supporteditcontroltype` (read 2026-12-23), which does not say which error; for MSAA, learn, `windows/win32/winauto/edit-control` (read 2026-12-23), which does. Measured here: a COM client of UI Automation gets an empty string and no error |
| Events of the item status, of being off screen and of the rectangle | learn, `windows/win32/winauto/uiauto-supporteditcontroltype` and `uiauto-supportlistitemcontroltype` (read 2026-12-23); identifiers and types from `uiauto-automation-element-propids` (read 2026-12-23) |
| Only a window whose thread is in a single-threaded apartment is answered | learn, `.../uiautomationcore/ne-uiautomationcore-provideroptions` (read 2026-12-23): providers in a multithreaded one are called in other threads. The refusal is tested in `tests/apartment.rs` |
| `UiaPoint` goes by value as two `double`s, and as words on x86 | the published structure and the calling conventions of each architecture; ARM64 was never built or run |
| Text pattern: empty range for the caret, selection of an empty range moves the caret, one rectangle for each line and none for an empty range, both text and value events, next larger unit for one that is not supported | learn, `windows/win32/winauto/uiauto-implementingtextandtextrange` and `.../nf-uiautomationcore-itextrangeprovider-move` (read 2026-12-22) |
| System caret under the drawn one | the first page above, "Interoperability with the System Caret"; the program makes it (`poc/leitor`) |
| Notification of what a live region says, from Windows 10 1709; `LiveRegionChanged` before it | learn, `.../nf-uiautomationcoreapi-uiaraisenotificationevent` (read 2026-12-22) |
| MSAA roles | learn, `windows/win32/winauto/object-roles` (read 2026-12-22) |
| MSAA children as simple elements, with ids that only the window understands | learn, `windows/win32/winauto/how-child-ids-are-used-in-parameters` (read 2026-12-22) |

## Our choices, to be reviewed

- Events come from comparing two pictures of the tree, not from the components. The first picture is taken when a client
  first asks for the tree.
- One object has all the interfaces, and `GetPatternProvider` says which ones count.
- A word starts where letters or digits do, as in the keys of the text field; the range at the end of the text is empty.
- The point of a character gives the position before it, also in its right half, where a click would put the caret after
  it: a client that asks for a point reads what is there. After the last character it is the end of the line; on a
  wrapped line, one character before it, where the text area puts the caret.
- `ElementSelected` needs to know that nothing else is chosen, and a list only gives the rows in view. In a list with
  multiple choice it is used when all the rows are there, or when the only one chosen in view gave its place to another;
  otherwise the change is told as added and removed.
- The rectangle is told only of the node with the focus, to keep an update cheap.
- A link that says whether it is chosen, inside a navigation, becomes the item of a list, and the navigation a list:
  Windows has no state for the current page. The list loses the landmark of the navigation. How a screen reader says it
  was not recorded.
- The text of a password is a string of bullets, one for each character, also when the component gives something else.
  The Text pattern gives them, and with them the length; the value change of a password carries no value.
- Steps of a range: 1 and a tenth of the range, because the contract does not tell the real ones.
- A tree item in MSAA has its level, from 0, as its value.
- `ascending` and `descending` as item status (and in the MSAA description), the verbs of the default action in MSAA ("Press", "Open") and the
  id `uui-live` are in English. Names of roles come from the host, or from the system when it gives none.
- Child ids start at `0x10000` and are never used again while the window lives.

## Prior knowledge, to be replaced

- The words of the default action in MSAA (Press, Open, Close, Check, Uncheck, Execute, Jump, Select, Switch) and which role has each.
- Which MSAA state goes with which state of ours, and the events of MSAA for each change. The numbers are from the headers;
  the pages about states and event constants were not read again.
- That a client may call back while an event is being raised, for which no borrow is held then. A change made meanwhile is
  told right after; whether messages arrive during it was not measured.
- That an apartment has to be initialised before `ProviderOptions_UseComThreading` counts.
- Heading level, landmark and "is dialog" properties for the roles of those names.

## From right to left (2026-12-24)

After `docs/rtl.md` section 6. Published (learn.microsoft.com, read on 2026-12-24): `FlowDirections` (0 as usual, 1 from right to left) and `UiaGetReservedMixedAttributeValue`; the number of
`UIA_TextFlowDirectionsAttributeId` (40028) is in "Text Attribute Identifiers". The flow is not supported while no line of the text goes from right to left, an empty range has that of its line, and a search gives the first stretch of
lines: ours. A client of .NET (`System.Windows.Automation`), on a window out of the screen, got the flow of each line, the mixed value for all of them, and the four searches, on Windows 11 on 2026-12-24. Characters and words are those of
`uui_core::unit`, as in the keys of the fields. No screen reader was tried with Hebrew or Arabic.
