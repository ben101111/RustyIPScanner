use crate::ui::Rect;
use crate::ui::*;
use std::ptr::null_mut;
use windows_sys::Win32::UI::WindowsAndMessaging::GetClientRect;
use windows_sys::{
    core::w,
    Win32::{
        Foundation::*,
        Graphics::{Gdi::*, GdiPlus::*},
    },
};
pub fn px(i: i32, scale: f32) -> i32 {
    (i as f32 * scale).round() as i32
}
pub unsafe fn font(size: i32, weight: i32, scale: f32) -> HFONT {
    CreateFontW(
        -px(size, scale),
        0,
        0,
        0,
        weight,
        0,
        0,
        0,
        DEFAULT_CHARSET.into(),
        0,
        0,
        CLEARTYPE_QUALITY.into(),
        0,
        w!("Segoe UI"),
    )
}
unsafe fn rectangle(g: *mut GpGraphics, rect: Rect, r: i32, color: u32, s: f32) {
    let Rect(x, y, w, h) = rect;
    let (x, y, w, h) = (
        px(x, s) as f32,
        px(y, s) as f32,
        (px(x + w, s) - px(x, s)) as f32,
        (px(y + h, s) - px(y, s)) as f32,
    );
    let mut brush = null_mut();
    if GdipCreateSolidFill(0xff000000 | color, &mut brush) != 0 {
        return;
    }
    let b = brush.cast();
    if r == 0 {
        GdipFillRectangle(g, b, x, y, w, h);
    } else if w == h && r * 2 >= rect.2 {
        GdipFillEllipse(g, b, x, y, w, h);
    } else {
        let d = (r as f32 * 2. * s).min(w).min(h);
        let mut p = null_mut();
        if GdipCreatePath(FillModeWinding, &mut p) == 0 {
            for (u, v, angle) in [
                (x, y, 180.),
                (x + w - d, y, 270.),
                (x + w - d, y + h - d, 0.),
                (x, y + h - d, 90.),
            ] {
                GdipAddPathArc(p, u, v, d, d, angle, 90.);
            }
            GdipClosePathFigure(p);
            GdipFillPath(g, b, p);
            GdipDeletePath(p);
        }
    }
    GdipDeleteBrush(b);
}
pub unsafe fn paint(hwnd: HWND, frame: &Frame, scale: f32) {
    let mut ps = PAINTSTRUCT::default();
    let dc = BeginPaint(hwnd, &mut ps);
    let mut rc = RECT::default();
    GetClientRect(hwnd, &mut rc);
    if rc.right <= 0 || rc.bottom <= 0 || dc.is_null() {
        EndPaint(hwnd, &ps);
        return;
    }
    let back = CreateCompatibleDC(dc);
    let bmp = CreateCompatibleBitmap(dc, rc.right, rc.bottom);
    if back.is_null() || bmp.is_null() {
        if !back.is_null() {
            DeleteDC(back);
        }
        if !bmp.is_null() {
            DeleteObject(bmp);
        }
        EndPaint(hwnd, &ps);
        return;
    }
    let before = SelectObject(back, bmp);
    if before.is_null() || before as isize == -1 {
        DeleteObject(bmp);
        DeleteDC(back);
        FillRect(dc, &rc, GetStockObject(WHITE_BRUSH));
        EndPaint(hwnd, &ps);
        return;
    }
    // A failed GDI+ initialization must never blit an uninitialized bitmap.
    if FillRect(back, &rc, GetStockObject(WHITE_BRUSH)) == 0 {
        SelectObject(back, before);
        DeleteObject(bmp);
        DeleteDC(back);
        EndPaint(hwnd, &ps);
        return;
    }
    let mut g = null_mut();
    if GdipCreateFromHDC(back, &mut g) == 0 {
        GdipSetPageUnit(g, UnitPixel);
        GdipSetSmoothingMode(g, SmoothingModeAntiAlias);
        GdipSetPixelOffsetMode(g, PixelOffsetModeHalf);
        GdipGraphicsClear(g, 0xfff3f6f7);
        for draw in &frame.shapes {
            match *draw {
                Draw::Box(rect, rad, c) => rectangle(g, rect, rad, c, scale),
                Draw::Line(x, y, x1, y1, w, c) => {
                    let mut pen = null_mut();
                    if GdipCreatePen1(0xff000000 | c, w * scale, UnitPixel, &mut pen) == 0 {
                        GdipSetPenStartCap(pen, LineCapRound);
                        GdipSetPenEndCap(pen, LineCapRound);
                        GdipDrawLine(
                            g,
                            pen,
                            x as f32 * scale,
                            y as f32 * scale,
                            x1 as f32 * scale,
                            y1 as f32 * scale,
                        );
                        GdipDeletePen(pen);
                    }
                }
                _ => {}
            }
        }
        GdipDeleteGraphics(g);
    }
    SetBkMode(back, TRANSPARENT as _);
    let mut fonts = std::collections::BTreeMap::new();
    let old = GetCurrentObject(back, OBJ_FONT as u32);
    for draw in &frame.shapes {
        if let Draw::Text(Rect(x, y, w, h), text, size, weight, color, align) = draw {
            let face = fonts
                .entry((*size, *weight))
                .or_insert_with(|| font(*size, *weight, scale));
            if !face.is_null() {
                SelectObject(back, *face);
            }
            let mut r = RECT {
                left: px(*x, scale),
                top: px(*y, scale),
                right: px(x + w, scale),
                bottom: px(y + h, scale),
            };
            let fmt = match align {
                Align::Left => DT_LEFT,
                Align::Right => DT_RIGHT,
                Align::Center => DT_CENTER,
            };
            SetTextColor(back, color.swap_bytes() >> 8);
            let s: Vec<u16> = text.encode_utf16().collect();
            if !s.is_empty() {
                DrawTextW(
                    back,
                    s.as_ptr(),
                    s.len() as i32,
                    &mut r,
                    fmt | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX,
                );
            }
        }
    }
    SelectObject(back, old);
    for f in fonts.values() {
        if !f.is_null() {
            DeleteObject(*f);
        }
    }
    BitBlt(dc, 0, 0, rc.right, rc.bottom, back, 0, 0, SRCCOPY);
    SelectObject(back, before);
    DeleteObject(bmp);
    DeleteDC(back);
    EndPaint(hwnd, &ps);
}
