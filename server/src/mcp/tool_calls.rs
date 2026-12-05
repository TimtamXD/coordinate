use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use super::arguments::{
    AddChoreArguments, AddItemsArguments, ChangeAmountArguments, ChangeChoreArguments,
    ChoreArguments, EntryArguments, NameArguments, NoteArguments, PlaceArguments, RangeArguments,
    UndoArguments,
};
use crate::chores::requests::{ChoreChanges, ChoreDraft, DayRange};
use crate::household::Household;
use crate::inventory::requests::{AmountChange, ItemDraft, PlaceFilter};
use crate::members::model::Actor;
use crate::notes::model::NoteDraft;
use crate::platform::errors::{HouseholdError, HouseholdResult};
use crate::shopping::model::ShoppingDraft;

pub enum ToolOutcome {
    Answer(String),
    UnknownTool,
}

pub fn call_tool(
    household: &Household,
    actor: &Actor,
    tool_name: &str,
    arguments: Value,
) -> HouseholdResult<ToolOutcome> {
    let answer = match tool_name {
        "who_am_i" => as_text(&household.profile(&actor.member)),
        "list_people" => as_text(&household.members()?),
        "list_chores" => {
            as_text(&household.chores(day_range(parse::<RangeArguments>(arguments)?))?)
        }
        "add_chore" => as_text(&add_chore(household, actor, parse(arguments)?)?),
        "change_chore" => as_text(&change_chore(household, actor, parse(arguments)?)?),
        "tick_off_chore" => {
            as_text(&household.finish_chore(actor, &parse::<ChoreArguments>(arguments)?.chore_id)?)
        }
        "fair_share" => {
            as_text(&household.fair_share(day_range(parse::<RangeArguments>(arguments)?))?)
        }
        _ => return call_inventory_tool(household, actor, tool_name, arguments),
    };
    Ok(ToolOutcome::Answer(answer))
}

fn call_inventory_tool(
    household: &Household,
    actor: &Actor,
    tool_name: &str,
    arguments: Value,
) -> HouseholdResult<ToolOutcome> {
    let answer = match tool_name {
        "list_inventory" => as_text(&household.items(PlaceFilter {
            place: parse::<PlaceArguments>(arguments)?.place,
        })?),
        "add_item" => as_text(&household.add_item(actor, parse::<ItemDraft>(arguments)?)?),
        "add_items" => {
            as_text(&household.add_items(actor, parse::<AddItemsArguments>(arguments)?.items)?)
        }
        "change_amount" => as_text(&change_amount(household, actor, parse(arguments)?)?),
        "what_needs_attention" => as_text(&household.items_needing_attention()?),
        "list_shopping" => as_text(&household.shopping_list()?),
        "add_to_shopping_list" => as_text(&household.add_to_shopping_list(
            actor,
            ShoppingDraft {
                name: parse::<NameArguments>(arguments)?.name,
            },
        )?),
        "mark_bought" => {
            as_text(&household.mark_bought(actor, &parse::<EntryArguments>(arguments)?.entry_id)?)
        }
        _ => return call_conversation_tool(household, actor, tool_name, arguments),
    };
    Ok(ToolOutcome::Answer(answer))
}

fn call_conversation_tool(
    household: &Household,
    actor: &Actor,
    tool_name: &str,
    arguments: Value,
) -> HouseholdResult<ToolOutcome> {
    let answer = match tool_name {
        "post_conversation_note" => {
            let note: NoteArguments = parse(arguments)?;
            household.post_note(
                actor,
                NoteDraft {
                    agent: None,
                    transcript: note.transcript,
                    summary: note.summary,
                },
            )?;
            "Posted to the dashboard inbox.".to_string()
        }
        "recent_changes" => as_text(&household.activity()?),
        "undo_change" => as_text(&household.undo(&parse::<UndoArguments>(arguments)?.change_id)?),
        _ => return Ok(ToolOutcome::UnknownTool),
    };
    Ok(ToolOutcome::Answer(answer))
}

fn add_chore(
    household: &Household,
    actor: &Actor,
    arguments: AddChoreArguments,
) -> HouseholdResult<crate::chores::model::Chore> {
    let assignee_id = assignee_id(household, arguments.assignee.as_deref())?;
    let draft = ChoreDraft {
        title: arguments.title,
        assignee_id,
        cadence: arguments.cadence,
        minutes: arguments.minutes,
        starts_at: arguments.starts_at,
    };
    household.add_chore(actor, draft)
}

fn change_chore(
    household: &Household,
    actor: &Actor,
    arguments: ChangeChoreArguments,
) -> HouseholdResult<crate::chores::model::Chore> {
    let changes = ChoreChanges {
        title: arguments.title,
        assignee_id: assignee_id(household, arguments.assignee.as_deref())?,
        cadence: arguments.cadence,
        minutes: arguments.minutes,
        starts_at: arguments.starts_at,
    };
    household.change_chore(actor, &arguments.chore_id, changes)
}

fn change_amount(
    household: &Household,
    actor: &Actor,
    arguments: ChangeAmountArguments,
) -> HouseholdResult<crate::inventory::model::ItemView> {
    let item = household.item_named(&arguments.name)?;
    household.adjust_item(
        actor,
        &item.id,
        AmountChange {
            change: arguments.change,
        },
    )
}

fn assignee_id(household: &Household, name: Option<&str>) -> HouseholdResult<Option<String>> {
    name.map(|name| household.member_named(name).map(|member| member.id))
        .transpose()
}

fn day_range(arguments: RangeArguments) -> DayRange {
    DayRange {
        from: arguments.from,
        to: arguments.to,
    }
}

fn parse<T: DeserializeOwned>(arguments: Value) -> HouseholdResult<T> {
    let arguments = if arguments.is_null() {
        Value::Object(Default::default())
    } else {
        arguments
    };
    serde_json::from_value(arguments).map_err(|problem| {
        HouseholdError::Invalid(format!("Those arguments don't fit this tool: {problem}"))
    })
}

fn as_text<T: Serialize>(value: &T) -> String {
    serde_json::to_string_pretty(value).unwrap_or_default()
}
