use libsql::{Connection, params};

use crate::platform::errors::HouseholdResult;

const TABLES_NAMING_PEOPLE: [&str; 2] = ["notes", "activity"];
const RECORD_TABLES: [&str; 3] = ["chores", "items", "shopping"];

pub async fn hand_over_history(
    connection: &Connection,
    household_id: &str,
    from_member_id: &str,
    to_member_id: &str,
) -> HouseholdResult<()> {
    for table in TABLES_NAMING_PEOPLE {
        connection
            .execute(
                &format!(
                    "UPDATE {table} SET member_id = ?1 WHERE member_id = ?2 AND household_id = ?3"
                ),
                params![to_member_id, from_member_id, household_id],
            )
            .await?;
    }
    connection
        .execute(
            "UPDATE feedback SET member_id = ?1 WHERE member_id = ?2",
            params![to_member_id, from_member_id],
        )
        .await?;
    let quoted_from = format!("\"{from_member_id}\"");
    let quoted_to = format!("\"{to_member_id}\"");
    for table in RECORD_TABLES {
        connection
            .execute(
                &format!("UPDATE {table} SET body = replace(body, ?1, ?2) WHERE household_id = ?3"),
                params![quoted_from.as_str(), quoted_to.as_str(), household_id],
            )
            .await?;
    }
    Ok(())
}
