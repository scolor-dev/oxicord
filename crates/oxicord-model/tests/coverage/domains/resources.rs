//! Domain: resources (the tables and examples of sku.mdx and application-identity-profile.mdx in
//! the official docs)
//!
//! Neither has types in the `OpenAPI` spec, so they are matched against the docs tables and
//! examples. Table and example names are prefixed with `SKU: ` / `Application Identity: `
//! (`PREFIXES` in docs.rs). Items inside the endpoint sections of
//! application-identity-profile.mdx are named `<section>: <heading>` (`SECTIONED` in docs.rs).

use oxicord_model::{
    ApplicationIdentities, ApplicationIdentity, ApplicationIdentityProfile,
    DeleteApplicationIdentity, DynamicField, DynamicFieldType, EditApplicationIdentityProfile,
    PrimaryProfileData, ProfileData, ProfileMedia, Sku, SkuFlags, SkuType,
};
use serde_json::{Value, json};

use crate::docs_registry::DocsRegistry;

pub fn register(r: &mut DocsRegistry) {
    sku(r);
    identity(r);
}

fn sku(r: &mut DocsRegistry) {
    r.object::<Sku>("SKU: SKU Structure");
    r.values::<SkuType>("SKU: SKU Types");
    r.values::<SkuFlags>("SKU: SKU Flags");
    r.example::<Sku>("SKU: SKU Example");
    r.fixup(drop_empty, SKU_FIXUP);
    r.example::<Vec<Sku>>("SKU: List SKUs");
    r.fixup(
        |v| v.as_array_mut().into_iter().flatten().for_each(drop_empty),
        SKU_FIXUP,
    );
}

fn identity(r: &mut DocsRegistry) {
    r.object::<ApplicationIdentity>("Application Identity: Application Identity Structure");
    r.object::<ApplicationIdentityProfile>(
        "Application Identity: Application Identity Profile Structure",
    );
    // The type cell is just `?object` (data the game uses freely)
    r.sample(
        "Application Identity: Application Identity Profile Structure",
        "metadata",
        |_| Ok(json!({"any": "thing"})),
    );
    r.object::<ProfileData>("Application Identity: Profile Data Structure");
    // The link in the type cell points at a value table (Dynamic Field Types), not a field table
    r.sample(
        "Application Identity: Profile Data Structure",
        "dynamic",
        |_| {
            Ok(json!([
                {"type": 1, "name": "s", "value": "text"},
                {"type": 2, "name": "n", "value": 1.5},
                {"type": 3, "name": "m", "value": {"url": "https://example.com/a.png"}}
            ]))
        },
    );
    r.object::<PrimaryProfileData>("Application Identity: Primary Profile Data Structure");
    // The type cell says `number` (fractions are accepted too)
    r.sample(
        "Application Identity: Primary Profile Data Structure",
        "playtime_hours",
        |_| Ok(json!(69.41)),
    );
    r.object::<ProfileMedia>("Application Identity: Media Structure");
    r.values::<DynamicFieldType>("Application Identity: Dynamic Field Types");
    r.object::<DynamicField>("Application Identity: Dynamic String Field Structure");
    r.object::<DynamicField>("Application Identity: Dynamic Number Field Structure");
    r.sample(
        "Application Identity: Dynamic Number Field Structure",
        "value",
        |_| Ok(json!(123.45)),
    );
    r.object::<DynamicField>("Application Identity: Dynamic Media Field Structure");
    r.object::<EditApplicationIdentityProfile>(
        "Application Identity: Update Application Identity Profile: JSON Params",
    );
    r.object::<DeleteApplicationIdentity>(
        "Application Identity: Delete Application Identity: JSON Params",
    );

    for table in [
        "Application Identity: Update Application Identity Profile: Path Parameters",
        "Application Identity: Get Application Identity Profile: Path Parameters",
        "Application Identity: Get Application Identities by User ID: Path Parameters",
        "Application Identity: Get Application Identities by External ID: Path Parameters",
        "Application Identity: Get Application Identities by External ID: Query Params",
        "Application Identity: Delete Application Identity: Path Parameters",
    ] {
        r.exclude_table(
            table,
            "path and query values; covered by the oxicord-rest endpoints \
             (endpoints/identities.rs) (checked by docs_only in tests/endpoints and \
             src/tests/docs_only.rs of oxicord-rest)",
        );
    }
    r.exclude_table(
        "Application Identity: Update Application Identity Profile: Limits",
        "a description of size limits (not a type; Discord checks them)",
    );
    r.exclude_table(
        "Application Identity: Update Application Identity Profile: Error Responses",
        "a description of errors (they arrive as Error::Discord in oxicord-rest)",
    );

    r.example::<ApplicationIdentityProfile>(
        "Application Identity: Example Application Identity Profile Object",
    );
    for title in [
        "Application Identity: Get Application Identities by User ID: Response",
        "Application Identity: Get Application Identities by External ID: Response",
    ] {
        r.example::<ApplicationIdentities>(title);
        r.fixup(
            fill_placeholders,
            "the example values are placeholders like `<user_id>`, \
             so the user IDs are set to snowflakes",
        );
    }
}

const SKU_FIXUP: &str = "Sku omits the fields that are null in the example and the empty \
     features (it does not distinguish null from omitted)";

/// Removes null fields and empty arrays.
fn drop_empty(v: &mut Value) {
    if let Some(sku) = v.as_object_mut() {
        sku.retain(|_, v| !v.is_null() && *v != json!([]));
    }
}

/// Replaces `"<user_id>"` in the example with a snowflake.
fn fill_placeholders(v: &mut Value) {
    for identity in v["identities"].as_array_mut().into_iter().flatten() {
        identity["user_id"] = json!("80351110224678912");
    }
}
