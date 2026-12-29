//! The parts of a pay page, rendered from the states their contracts declare
//! (`contracts/ui/order-summary`, `payment-method-picker`, `payment-status`, `payment-receipt`,
//! `payment-method-card`, `subscription-status`, `invoice`, `plan-picker`, `usage-meter`, and
//! `contracts/app/money`). `contracts.rs` holds that markup to the contracts and `components.rs` to
//! its goldens, which the Astro suite compares its own build with.

use mzizi_roots::components::{
    app_money, invoice, money, order_summary, payment_method_card, payment_method_picker,
    payment_receipt, payment_status, plan_picker, subscription_status, usage_meter,
};
use mzizi_roots::node::Node;
use serde_json::Value;

/// The registry builds [`render`] draws.
pub const RENDERED: &[&str] = &[
    "app-money",
    "invoice",
    "order-summary",
    "payment-method-card",
    "payment-method-picker",
    "payment-receipt",
    "payment-status",
    "plan-picker",
    "subscription-status",
    "usage-meter",
];

fn text(v: &Value) -> Option<String> {
    v.as_str().map(str::to_owned)
}

fn currency(props: &Value) -> money::Currency {
    money::Currency::parse(props["currency"].as_str().expect("currency")).expect("ISO 4217")
}

fn lines(props: &Value) -> Vec<order_summary::OrderLine> {
    props["lines"]
        .as_array()
        .expect("lines")
        .iter()
        .map(|line| order_summary::OrderLine {
            label: text(&line["label"]).expect("label"),
            detail: text(&line["detail"]),
            amount_minor: line["amountMinor"].as_i64().expect("amountMinor"),
            kind: match line["kind"].as_str() {
                Some("fee") => order_summary::LineKind::Fee,
                Some("tax") => order_summary::LineKind::Tax,
                Some("discount") => order_summary::LineKind::Discount,
                _ => order_summary::LineKind::Item,
            },
        })
        .collect()
}

fn details(props: &Value) -> Vec<payment_receipt::ReceiptDetail> {
    props["details"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|d| payment_receipt::ReceiptDetail {
            label: text(&d["label"]).expect("label"),
            value: text(&d["value"]).expect("value"),
        })
        .collect()
}

fn texts(list: &Value) -> Vec<String> {
    list.as_array()
        .into_iter()
        .flatten()
        .filter_map(text)
        .collect()
}

fn party(party: &Value) -> invoice::InvoiceParty {
    invoice::InvoiceParty {
        name: text(&party["name"]).expect("name"),
        lines: texts(&party["lines"]),
    }
}

fn level(props: &Value) -> u8 {
    props["headingLevel"].as_u64().unwrap_or(2) as u8
}

/// Render one state (`{ "props": …, "slots": … }`) of a payment part, or `None` for any other.
pub fn render(registry: &str, state: &Value) -> Option<String> {
    let p = &state["props"];
    let slot = |name: &str| -> Vec<Node> {
        text(&state["slots"][name])
            .map(Node::text)
            .into_iter()
            .collect()
    };
    let or = |name: &str, default: &str| text(&p[name]).unwrap_or_else(|| default.to_owned());
    Some(match registry {
        "app-money" => app_money::render(&app_money::RenderProps {
            money: money::Money::new(p["amountMinor"].as_i64().expect("amountMinor"), currency(p)),
            locale: or("locale", ""),
            display: match p["display"].as_str() {
                Some("code") => money::CurrencyDisplay::Code,
                _ => money::CurrencyDisplay::Symbol,
            },
            class: or("class", ""),
        }),
        "order-summary" => order_summary::render(&order_summary::RenderProps {
            title: text(&p["title"]),
            total_label: or("totalLabel", "Total"),
            id: or("id", "order-summary"),
            heading_level: level(p),
            ..order_summary::RenderProps::new(
                lines(p),
                p["totalMinor"].as_i64().expect("totalMinor"),
                currency(p),
                or("locale", ""),
            )
        }),
        "payment-method-picker" => {
            let methods = p["methods"]
                .as_array()
                .expect("methods")
                .iter()
                .map(|m| payment_method_picker::PaymentMethod {
                    id: text(&m["id"]).expect("id"),
                    label: text(&m["label"]).expect("label"),
                    icon: text(&m["icon"]),
                    image: text(&m["image"]),
                    note: text(&m["note"]),
                    needs_phone: m["needsPhone"] == true,
                })
                .collect();
            let phone = &p["phone"];
            let base = payment_method_picker::PhoneField::default();
            payment_method_picker::render(&payment_method_picker::RenderProps {
                name: or("name", "method"),
                selected: text(&p["selected"]),
                error: text(&p["error"]),
                phone: payment_method_picker::PhoneField {
                    name: text(&phone["name"]).unwrap_or(base.name),
                    label: text(&phone["label"]).unwrap_or(base.label),
                    hint: text(&phone["hint"]),
                    value: text(&phone["value"]),
                    error: text(&phone["error"]),
                },
                id: or("id", "payment-method"),
                ..payment_method_picker::RenderProps::new(or("legend", ""), methods)
            })
        }
        "payment-status" => {
            let state =
                payment_status::PaymentState::from_slug(p["state"].as_str().expect("state"));
            payment_status::render(&payment_status::RenderProps {
                title: text(&p["title"]),
                message: text(&p["message"]),
                id: or("id", "payment-status"),
                heading_level: level(p),
                children: slot("default"),
                actions: slot("actions"),
                ..payment_status::RenderProps::new(state)
            })
        }
        "payment-receipt" => payment_receipt::render(&payment_receipt::RenderProps {
            title: or("title", ""),
            reference: or("reference", ""),
            reference_label: or("referenceLabel", "Reference"),
            date: or("date", ""),
            date_text: or("dateText", ""),
            date_label: or("dateLabel", "Date"),
            details: details(p),
            lines_title: text(&p["linesTitle"]),
            lines: lines(p),
            total_minor: p["totalMinor"].as_i64().expect("totalMinor"),
            total_label: or("totalLabel", "Total"),
            currency: currency(p),
            locale: or("locale", ""),
            id: or("id", "payment-receipt"),
            heading_level: level(p),
            actions: slot("actions"),
        }),
        "payment-method-card" => payment_method_card::render(&payment_method_card::RenderProps {
            detail: text(&p["detail"]),
            icon: text(&p["icon"]),
            image: text(&p["image"]),
            note: text(&p["note"]),
            problem: text(&p["problem"]),
            is_default: p["isDefault"] == true,
            default_label: or("defaultLabel", "Default"),
            actions: slot("actions"),
            ..payment_method_card::RenderProps::new(or("label", ""))
        }),
        "subscription-status" => {
            let state = subscription_status::SubscriptionState::from_slug(
                p["state"].as_str().expect("state"),
            );
            subscription_status::render(&subscription_status::RenderProps {
                title: text(&p["title"]),
                message: text(&p["message"]),
                date: text(&p["date"]),
                date_text: text(&p["dateText"]),
                date_label: text(&p["dateLabel"]),
                id: or("id", "subscription-status"),
                heading_level: level(p),
                actions: slot("actions"),
                ..subscription_status::RenderProps::new(state)
            })
        }
        "invoice" => {
            let base = invoice::RenderProps::new(
                or("number", ""),
                party(&p["from"]),
                party(&p["to"]),
                currency(p),
                or("locale", ""),
            );
            invoice::render(&invoice::RenderProps {
                title: or("title", ""),
                state: p["state"]
                    .as_str()
                    .and_then(invoice::InvoiceState::from_slug),
                state_label: text(&p["stateLabel"]),
                date: or("date", ""),
                date_text: or("dateText", ""),
                due: text(&p["due"]),
                due_text: text(&p["dueText"]),
                details: details(p),
                lines: lines(p),
                total_minor: p["totalMinor"].as_i64().expect("totalMinor"),
                owed_minor: p["owedMinor"].as_i64(),
                note: text(&p["note"]),
                lines_title: text(&p["linesTitle"]),
                number_label: or("numberLabel", &base.number_label),
                date_label: or("dateLabel", &base.date_label),
                due_label: or("dueLabel", &base.due_label),
                from_label: or("fromLabel", &base.from_label),
                to_label: or("toLabel", &base.to_label),
                total_label: or("totalLabel", &base.total_label),
                owed_label: or("owedLabel", &base.owed_label),
                id: or("id", "invoice"),
                heading_level: level(p),
                actions: slot("actions"),
                ..base
            })
        }
        "plan-picker" => {
            let plans = p["plans"]
                .as_array()
                .expect("plans")
                .iter()
                .map(|plan| plan_picker::PlanOption {
                    id: text(&plan["id"]).expect("id"),
                    label: text(&plan["label"]).expect("label"),
                    note: text(&plan["note"]),
                    tag: text(&plan["tag"]),
                    amount_minor: plan["amountMinor"].as_i64(),
                    price_text: text(&plan["priceText"]),
                    interval: plan["interval"]
                        .as_str()
                        .and_then(plan_picker::PlanInterval::from_slug),
                    features: texts(&plan["features"]),
                })
                .collect();
            let per = |name: &str, default: String| text(&p["per"][name]).unwrap_or(default);
            let base = plan_picker::PerWords::default();
            plan_picker::render(&plan_picker::RenderProps {
                name: or("name", "plan"),
                selected: text(&p["selected"]),
                error: text(&p["error"]),
                per: plan_picker::PerWords {
                    day: per("day", base.day),
                    week: per("week", base.week),
                    month: per("month", base.month),
                    year: per("year", base.year),
                },
                id: or("id", "plan"),
                ..plan_picker::RenderProps::new(
                    or("legend", ""),
                    plans,
                    currency(p),
                    or("locale", ""),
                )
            })
        }
        "usage-meter" => {
            let word = |name: &str, default: String| text(&p["words"][name]).unwrap_or(default);
            let base = usage_meter::UsageWords::default();
            usage_meter::render(&usage_meter::RenderProps {
                max: p["max"].as_f64(),
                note: text(&p["note"]),
                words: usage_meter::UsageWords {
                    ok: word("ok", base.ok),
                    near: word("near", base.near),
                    full: word("full", base.full),
                    over: word("over", base.over),
                },
                actions: slot("actions"),
                ..usage_meter::RenderProps::new(
                    or("id", ""),
                    or("label", ""),
                    p["value"].as_f64().expect("value"),
                    or("text", ""),
                )
            })
        }
        _ => return None,
    })
}
