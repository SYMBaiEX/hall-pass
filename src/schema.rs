//! Derive field shapes from the wire types. Add the editor-facing v1 constraints
//! that plain String/Vec fields cannot express. Cross-references stay in parse().
use crate::{Module, registry::Registry};
use serde_json::{Value, json};

pub fn schema(catalog: bool) -> Value {
    let mut s = if catalog {
        json!(schemars::schema_for!(Registry))
    } else {
        json!(schemars::schema_for!(Module))
    };
    s["properties"]["format"]["const"] = json!(1);
    if catalog {
        s["properties"]["entries"]["maxItems"] = json!(2000);
        s["$defs"]["Listing"]["properties"]["sha256"]["pattern"] = json!("^[0-9a-f]{64}$");
    } else {
        let p = &mut s["properties"];
        p["courses"]["minItems"] = json!(1);
        p["courses"]["maxItems"] = json!(50);
        p["objectives"]["minItems"] = json!(1);
        for key in ["published", "revised"] {
            p[key]["format"] = json!("date")
        }
        for (k, field) in [("Chapter", "lessons"), ("Course", "chapters")] {
            s["$defs"][k]["properties"][field]["minItems"] = json!(1);
        }
        for name in ["Asset", "Chapter", "Course", "Lesson", "Exercise"] {
            let id = &mut s["$defs"][name]["properties"]["id"];
            id["pattern"] = json!("^[a-z0-9](?:[a-z0-9-]*[a-z0-9])?$");
            id["maxLength"] = json!(86);
        }
        s["$defs"]["Citation"]["properties"]["checked"]["format"] = json!("date");
        s["$defs"]["Citation"]["properties"]["url"]["pattern"] = json!("^https://");
        s["$defs"]["Asset"]["properties"]["kind"]["enum"] =
            json!(["png", "mp4", "wav", "diagram", "text"]);
        let e = &mut s["$defs"]["Exercise"];
        e["properties"]["kind"]["enum"] = json!([
            "pick",
            "order",
            "answer",
            "portfolio",
            "py",
            "js",
            "ts",
            "sql",
            "hash",
            "sig",
            "mine",
            "utxo",
            "locks",
            "votes",
            "tlv",
            "line",
            "rate",
            "pods",
            "circuit",
            "pair"
        ]);
        e["properties"]["xp"]["minimum"] = json!(1);
        e["properties"]["xp"]["maximum"] = json!(100);
        e["properties"]["files"]["maxProperties"] = json!(6);
        let other_kinds: Vec<_> = e["properties"]["kind"]["enum"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|k| *k != "portfolio")
            .cloned()
            .collect();
        e["allOf"] = json!([
         {"if":{"properties":{"kind":{"enum":other_kinds}}},"then":{"required":[],"properties":{"min_words":{"const":0},"max_words":{"const":0}}}},
         {"if":{"properties":{"kind":{"enum":["py","js","ts","sql"]}}},"then":{"required":["starter","expected"],"properties":{"starter":{"minLength":1},"expected":{"minLength":1}}}},
         {"if":{"properties":{"kind":{"enum":["pick","order"]}}},"then":{"required":["options"],"properties":{"options":{"minItems":2,"maxItems":12,"uniqueItems":true}}}},
         {"if":{"properties":{"kind":{"enum":["portfolio"]}}},"then":{
            "required":["options"],
            "properties":{
                "options":{"minItems":3,"maxItems":5,"uniqueItems":true,
                    "items":{"type":"string","pattern":r"^(?![\s\S]*~)\s*\S"}},
                "solution":{
                    "description":"Model response for self-review. At least 120 words across three distinct paragraphs separated by blank lines. App and registry also check UTF-8 byte length, paragraph substance and repetition.",
                    "maxLength":crate::grade::PORTFOLIO_MAX_BYTES,
                    "pattern":r"^(?=\s*\S+(?:\s+\S+){119})(?:[^\S\n]*\n)*(?:(?:[^\S\n]*\S[^\n]*\n)+(?:[^\S\n]*\n)+){2}[^\S\n]*\S"
                },
                "starter":{"maxLength":0},"expected":{"maxLength":0},
                "files":{"maxProperties":0},"tests":{"maxLength":0},"compare_oracle":{"const":false}
            }
         }}
        ]);
    }
    let fields = if catalog {
        &mut s["$defs"]["Listing"]["properties"]
    } else {
        &mut s["properties"]
    };
    fields["minutes"]["minimum"] = json!(1);
    fields["difficulty"]["enum"] = json!(["Beginner", "Intermediate", "Advanced", "Mixed"]);
    fields["id"]["maxLength"] = json!(100);
    fields["id"]["pattern"] =
        json!(r"^[a-z0-9](?:[a-z0-9-]*[a-z0-9])?(?:\.[a-z0-9](?:[a-z0-9-]*[a-z0-9])?)+$");
    for key in [
        "title",
        "description",
        "author",
        "license",
        "category",
        "version",
        "id",
    ] {
        fields[key]["minLength"] = json!(1)
    }
    s
}
