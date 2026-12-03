// TODO: Suggest a .vscode/settings.json for the API repository which runs cargo check && taxman --check
// TODO: For these purposes, the result of stage 1 (gathering) should be cached in $TARGET,
//       with some configurable TTL (default, like 1 hour).
// TODO: Question marks should use the Help/Info type of message.

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Money {}

taxman::patch! {
    #[append(
        // Warn on manually specifying a trait already set to auto-derive based on
        // workspace settings.
        derive(Clone, Debug),
        doc = "Happy Hour!"
    )]
    schema "VatRegistration" as Y ~ struct {
        "original-field" as rust_field: usize,
        "amount": _,
        #[prepend(
            doc = "Rate as a percentage.",
        )]
        // #[replace(serde(default, skip_serializing_if = "is_default"))]
        "rate" as ?: std::collections::HashSet<_>,
        "legacy": _?,
        "enum" as enumeration: _?,
    }

    schema at
        ["/pets/{petId}"].put.response(200).content(JSON) as ?
    ~ struct {
        #[replace(doc = "Updated name of the pet")]
        "name" as non_compliant_name: String?,
        #[replace(doc = "Updated status of the pet")]
        "status": String,
    }

    // TODO: Should warn on an empty struct/enum schema
    schema at ["/account/{id}"].get.response(200).content(JSON) ~ struct {}
    // TODO: And this, which does absolutely nothing.
    schema at ["/account/{id}"].get.response(200).content(JSON) ~ type _;

    // Also should error on duplicate targets for patches.
}
