use std::{env, fs, path::PathBuf};

use quote::{format_ident, quote};
use syn::{Item, parse_quote};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let core = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../crates/core/src");
    let output = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo OUT_DIR"));
    let mut modules = quote! {};
    for module in ["condition", "observation", "plan"] {
        let filename = format!("{module}.rs");
        let source = core.join(&filename);
        println!("cargo:rerun-if-changed={}", source.display());
        let file = syn::parse_file(&fs::read_to_string(source)?)?;
        let items = file.items.into_iter().filter_map(|mut item| {
            let attrs = match &mut item {
                Item::Enum(item) => &mut item.attrs,
                Item::Struct(item) => &mut item.attrs,
                Item::Use(_) => return Some(item),
                _ => return None,
            };
            attrs.push(parse_quote!(#[derive(specta::Type, ts_rs::TS)]));
            Some(item)
        });
        let name = format_ident!("{module}");
        modules.extend(quote! {
            #[allow(dead_code, unused_imports)]
            mod #name { #(#items)* }
        });
    }
    fs::write(output.join("contract.rs"), modules.to_string())?;
    Ok(())
}
