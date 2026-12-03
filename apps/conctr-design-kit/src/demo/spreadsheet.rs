use conctr_ui_dioxus::ui::data_grid::{Grid, GridCell, GridHeaderCell};
use dioxus::prelude::*;

const HEADERS: [&str; 6] = ["Item", "SKU", "Qty", "Unit price", "Discount %", "Total"];
const ITEMS: [(&str, &str, u16, u32, u32); 8] = [
    ("Orders connector, annual", "CN-100", 12, 480, 0),
    ("Webhook add-on", "CN-210", 4, 120, 10),
    ("SAP OData adapter", "CN-330", 2, 950, 5),
    ("SOAP/WSDL importer", "CN-340", 2, 640, 0),
    ("Premium support", "CN-900", 1, 2400, 15),
    ("Sandbox environment", "CN-120", 3, 150, 0),
    ("Audit log retention", "CN-410", 1, 300, 0),
    ("Extra seats (10 pack)", "CN-500", 6, 90, 20),
];

#[derive(Clone)]
struct OrderLine {
    name: String,
    sku: String,
    quantity: u16,
    price_cents: u32,
    discount: u8,
}

impl OrderLine {
    fn total(&self) -> u64 {
        (u64::from(self.quantity) * u64::from(self.price_cents) * u64::from(100 - self.discount)
            + 50)
            / 100
    }

    fn value(&self, column: usize) -> String {
        match column {
            0 => self.name.clone(),
            1 => self.sku.clone(),
            2 => self.quantity.to_string(),
            3 => amount(self.price_cents.into()),
            4 => self.discount.to_string(),
            _ => amount(self.total()),
        }
    }

    fn update(&mut self, column: usize, value: &str) -> Option<()> {
        let value = value.trim();
        match column {
            0 if !value.is_empty() => self.name = value.into(),
            1 if !value.is_empty() => self.sku = value.into(),
            2 => self.quantity = value.parse().ok()?,
            3 => {
                let (whole, fraction) = value.split_once('.').unwrap_or((value, ""));
                if fraction.len() > 2 || !fraction.bytes().all(|c| c.is_ascii_digit()) {
                    return None;
                }
                let cents = format!("{fraction:0<2}").parse().ok()?;
                self.price_cents = whole
                    .parse::<u32>()
                    .ok()?
                    .checked_mul(100)?
                    .checked_add(cents)?;
            }
            4 => self.discount = value.parse().ok().filter(|n| *n <= 100)?,
            _ => return None,
        }
        Some(())
    }
}

fn amount(cents: u64) -> String {
    format!("{}.{:02}", cents / 100, cents % 100)
}

fn focus_cell(row: usize, column: usize) {
    document::eval(&format!(
        "document.getElementById('order-cell-{row}-{column}')?.focus()"
    ));
}

/// Select a cell to navigate, double-click or press F2 to edit, or type to replace.
#[component]
pub fn SpreadsheetDemo() -> Element {
    let mut rows = use_signal(|| {
        ITEMS.map(|(name, sku, quantity, price, discount)| OrderLine {
            name: name.into(),
            sku: sku.into(),
            quantity,
            price_cents: price * 100,
            discount: discount as u8,
        })
    });
    let rowcount = use_signal(|| ITEMS.len() as i32 + 3);
    let mut selected = use_signal(|| (1usize, 3usize));
    let mut editing = use_signal(|| None::<(usize, usize)>);
    let mut draft = use_signal(String::new);
    let mut invalid = use_signal(|| false);
    let mut finish = move |discard_invalid: bool| {
        if let Some((r, c)) = editing() {
            let updated = rows.write()[r].update(c, &draft.read()).is_some();
            if !updated && !discard_invalid {
                invalid.set(true);
                return false;
            }
            editing.set(None);
            invalid.set(false);
        }
        true
    };
    let (row, col) = selected();
    let letter = char::from(b'A' + col as u8);
    let total_qty: u32 = rows.read().iter().map(|r| u32::from(r.quantity)).sum();
    let total: u64 = rows.read().iter().map(OrderLine::total).sum();
    rsx! {
        section { class: "cn-order-sheet", aria_label: "Order spreadsheet",
            div { class: "cn-sheet-formula",
                code { "{letter}{row + 2}" } i { aria_hidden: "true", "fx" }
                output { if editing().is_some() { "{draft}" } else { {rows.read()[row].value(col)} } }
            }
            Grid { rowcount, colcount: 7, style: "", class: "cn-sheet-scroll",
                div { role: "row", class: "cn-sheet-heading",
                    div { role: "columnheader", aria_label: "Row number", "#" }
                    for (c, label) in HEADERS.iter().enumerate() {
                        GridHeaderCell { column: c.to_string(), colindex: c as i32 + 2, "{label}" }
                    }
                }
                div { role: "row", class: "cn-sheet-group",
                    span { role: "rowheader", "1" } span { role: "gridcell", aria_colspan: "6", "Order 4711, Acme GmbH" }
                }
                for r in 0..ITEMS.len() {
                    div { role: "row",
                        span { role: "rowheader", "{r + 2}" }
                        for (c, label) in HEADERS.iter().enumerate() {
                            GridCell { column: c.to_string(), colindex: c as i32 + 2, active: selected() == (r,c),
                                input {
                                    id: "order-cell-{r}-{c}", aria_label: "{label}, row {r + 2}",
                                    readonly: editing() != Some((r,c)), tabindex: if selected() == (r,c) { "0" } else { "-1" },
                                    aria_invalid: editing() == Some((r,c)) && invalid(),
                                    value: if editing() == Some((r,c)) { draft() } else { rows.read()[r].value(c) },
                                    onfocus: move |_| selected.set((r,c)),
                                    ondoubleclick: move |_| {
                                        if c < 5 { draft.set(rows.read()[r].value(c)); editing.set(Some((r,c))); }
                                    },
                                    oninput: move |e| { draft.set(e.value()); invalid.set(false); },
                                    onblur: move |_| { if editing() == Some((r,c)) { finish(true); } },
                                    onkeydown: move |e| {
                                        let key = e.key();
                                        if key == Key::Escape {
                                            editing.set(None); invalid.set(false); return;
                                        }
                                        let in_edit = editing() == Some((r,c));
                                        if !in_edit && c < 5 {
                                            match &key {
                                                Key::F2 => { e.prevent_default(); draft.set(rows.read()[r].value(c)); editing.set(Some((r,c))); return; }
                                                Key::Character(ch) if !e.modifiers().ctrl() && !e.modifiers().meta() && !e.modifiers().alt() => {
                                                    e.prevent_default(); draft.set(ch.clone()); editing.set(Some((r,c))); return;
                                                }
                                                _ => {}
                                            }
                                        }
                                        let back = e.modifiers().shift();
                                        let index = r*6+c;
                                        let next = match key {
                                            Key::Enter => (if back {r.saturating_sub(1)} else {(r+1).min(ITEMS.len()-1)}, c),
                                            Key::Tab if back && index>0 => ((index-1)/6,(index-1)%6),
                                            Key::Tab if !back && index+1<ITEMS.len()*6 => ((index+1)/6,(index+1)%6),
                                            Key::ArrowLeft if !in_edit => (r,c.saturating_sub(1)),
                                            Key::ArrowRight if !in_edit => (r,(c+1).min(5)),
                                            Key::ArrowUp if !in_edit => (r.saturating_sub(1),c),
                                            Key::ArrowDown if !in_edit => ((r+1).min(ITEMS.len()-1),c),
                                            _ => return,
                                        };
                                        e.prevent_default();
                                        if finish(false) { focus_cell(next.0,next.1); }
                                    },
                                }
                            }
                        }
                    }
                }
                div { role: "row", class: "cn-sheet-total",
                    for value in [String::new(), "Total".into(), String::new(), total_qty.to_string(), String::new(), String::new(), amount(total)] {
                        span { role: "gridcell", "{value}" }
                    }
                }
            }
            if invalid() { p { role: "alert", "Enter a valid {HEADERS[col].to_lowercase()} or press Escape to cancel." } }
        }
    }
}
