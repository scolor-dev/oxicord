//! 分野: resources (公式ドキュメントの sku.mdx と application-identity-profile.mdx の表と例)
//!
//! どちらも仕様 (`OpenAPI`) に型がないので、ドキュメントの表と例と突き合わせる。
//! 表と例の名前には `SKU: ` / `Application Identity: ` を前に付ける (docs.rs の `PREFIXES`)。
//! application-identity-profile.mdx のエンドポイントの節の中のものは `節: 見出し` になる
//! (docs.rs の `SECTIONED`)。

use discord_model::{
    ApplicationIdentities, ApplicationIdentity, ApplicationIdentityProfile,
    DeleteApplicationIdentity, DynamicField, DynamicFieldType, PrimaryProfileData, ProfileData,
    ProfileMedia, Sku, SkuFlags, SkuType, UpdateApplicationIdentityProfile,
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
    // 型の欄が `?object` だけ (ゲームが自由に使うデータ)
    r.sample(
        "Application Identity: Application Identity Profile Structure",
        "metadata",
        |_| Ok(json!({"any": "thing"})),
    );
    r.object::<ProfileData>("Application Identity: Profile Data Structure");
    // 型の欄のリンクが、項目の表ではなく値の表 (Dynamic Field Types) を指している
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
    // 型の欄の `number` (小数も受け付ける)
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
    r.object::<UpdateApplicationIdentityProfile>(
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
            "パスとクエリの値。discord-rest のエンドポイント (endpoints/identities.rs) が受け持つ \
             (discord-rest の tests/endpoints の docs_only と src/tests/docs_only.rs が確かめる)",
        );
    }
    r.exclude_table(
        "Application Identity: Update Application Identity Profile: Limits",
        "大きさの上限の説明 (型ではない。Discord が確かめる)",
    );
    r.exclude_table(
        "Application Identity: Update Application Identity Profile: Error Responses",
        "エラーの説明 (discord-rest の Error::Discord で届く)",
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
            "例の値が `<user_id>` のような置き場所なので、ユーザーの ID を snowflake にする",
        );
    }
}

const SKU_FIXUP: &str =
    "Sku は、例の値が null の項目と空の features を省いて書く (null と省略を区別しない)";

/// null の項目と空の配列を除く。
fn drop_empty(v: &mut Value) {
    if let Some(sku) = v.as_object_mut() {
        sku.retain(|_, v| !v.is_null() && *v != json!([]));
    }
}

/// 例の `"<user_id>"` を snowflake にする。
fn fill_placeholders(v: &mut Value) {
    for identity in v["identities"].as_array_mut().into_iter().flatten() {
        identity["user_id"] = json!("80351110224678912");
    }
}
