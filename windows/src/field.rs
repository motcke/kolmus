//! What is around the cursor, as Windows' accessibility tells it. Many programs tell little or nothing, so everything
//! here is a hint: without an answer the text is typed anyway.

use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoUninitialize};
use windows::Win32::UI::Accessibility::*;
use windows::core::Result;

#[derive(Clone, Copy, Debug)]
pub struct Field {
    /// False when the focus is surely not on something to type in: a button, a list, a page that is only read. There
    /// letters are commands.
    pub takes_text: bool,
    /// The character before the cursor. Outer None: unknown. Inner None: the text starts here.
    pub before: Option<Option<char>>,
}

impl Default for Field {
    fn default() -> Field {
        Field { takes_text: true, before: None }
    }
}

/// Asks on another thread, since the program in front may take its time to answer.
pub fn look() -> Receiver<Field> {
    let (tell, answer) = channel();
    std::thread::spawn(move || unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let mut f = ask();
        // a browser starts to tell about its pages only once it is asked, and at first says there is no field
        for _ in 0..4 {
            if !matches!(&f, Ok((a, true)) if !a.takes_text || a.before.is_none()) {
                break;
            }
            std::thread::sleep(Duration::from_millis(100));
            f = ask();
        }
        let _ = tell.send(f.map(|f| f.0).unwrap_or_default());
        CoUninitialize();
    });
    answer
}

/// And whether it is in a browser, or a program made of one.
unsafe fn ask() -> Result<(Field, bool)> {
    unsafe {
        let ui: IUIAutomation = CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER)?;
        let e = ui.GetFocusedElement()?;
        let writable = e.GetCurrentPatternAs::<IUIAutomationValuePattern>(UIA_ValuePatternId).and_then(|v| v.CurrentIsReadOnly()).map(|r| !r.as_bool());
        let kind = e.CurrentControlType()?;
        const COMMANDS: [UIA_CONTROLTYPE_ID; 13] = [
            UIA_ButtonControlTypeId,
            UIA_CheckBoxControlTypeId,
            UIA_HyperlinkControlTypeId,
            UIA_ImageControlTypeId,
            UIA_ListControlTypeId,
            UIA_ListItemControlTypeId,
            UIA_MenuControlTypeId,
            UIA_MenuBarControlTypeId,
            UIA_MenuItemControlTypeId,
            UIA_RadioButtonControlTypeId,
            UIA_TabItemControlTypeId,
            UIA_TreeControlTypeId,
            UIA_TreeItemControlTypeId,
        ];
        let web = matches!(e.CurrentFrameworkId()?.to_string().as_str(), "Chrome" | "Gecko");
        let page = web && kind == UIA_DocumentControlTypeId;
        let takes_text = if page { writable != Ok(false) } else { !COMMANDS.contains(&kind) || writable == Ok(true) };
        Ok((Field { takes_text, before: before(&e).ok() }, web))
    }
}

unsafe fn before(e: &IUIAutomationElement) -> Result<Option<char>> {
    unsafe {
        let text: IUIAutomationTextPattern = e.GetCurrentPatternAs(UIA_TextPatternId)?;
        let r = text.GetSelection()?.GetElement(0)?;
        if r.MoveEndpointByUnit(TextPatternRangeEndpoint_Start, TextUnit_Character, -1)? == 0 {
            return Ok(None);
        }
        Ok(r.GetText(2)?.to_string().chars().next())
    }
}
