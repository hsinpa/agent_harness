//! Compile-time macros for the harness.
//!
//! A procedural macro is a Rust function that the *compiler* calls while it
//! compiles your code. It receives source code as tokens and returns new tokens.

use proc_macro::TokenStream;
use quote::{format_ident, quote};
use syn::{Expr, FnArg, ItemFn, Lit, Meta, Pat, parse_macro_input};

/// Mark a function as a tool the LLM can call.
///
/// ```ignore
/// /// Read a text file from disk.
/// #[tool]
/// pub fn read(path: String) -> String { ... }
/// ```
///
/// keeps `read` unchanged and generates a struct `ReadTool` that implements
/// `crate::llm::tools::Tool`. Every parameter type must implement
/// `crate::llm::tools::ToolParam`, and the function must return `String`.
#[proc_macro_attribute]
pub fn tool(_attr: TokenStream, item: TokenStream) -> TokenStream {
    // 1. Parse the raw tokens into a syntax tree for a function (`ItemFn`).
    //    If #[tool] was put on something that isn't a function, this
    //    reports a compile error for us.
    let func = parse_macro_input!(item as ItemFn);

    // 2. The function's name, e.g. `read`.
    let fn_name = &func.sig.ident;

    // 3. The doc comment. Each `/// line` arrives as an attribute
    //    `#[doc = " line"]`, so we collect the text of every doc attribute.
    let mut doc_lines: Vec<String> = Vec::new();
    for attr in &func.attrs {
        if !attr.path().is_ident("doc") {
            continue; // some other attribute, e.g. #[inline]
        }
        if let Meta::NameValue(name_value) = &attr.meta
            && let Expr::Lit(expr_lit) = &name_value.value
            && let Lit::Str(text) = &expr_lit.lit
        {
            doc_lines.push(text.value().trim().to_string());
        }
    }
    let description = doc_lines.join("\n").trim().to_string();

    // 4. The parameters. For `fn read(path: String)` we collect:
    //    arg_idents = [path]      (identifier, to use as a Rust variable)
    //    arg_names  = ["path"]    (string, to use as a JSON key)
    //    arg_types  = [String]    (the type, to ask ToolParam about it)
    let mut arg_idents = Vec::new();
    let mut arg_names = Vec::new();
    let mut arg_types = Vec::new();
    for input in &func.sig.inputs {
        // `FnArg::Receiver` would be `self`; tools are plain functions.
        let FnArg::Typed(pat_type) = input else {
            return syn::Error::new_spanned(input, "#[tool] functions cannot take `self`")
                .to_compile_error()
                .into();
        };
        // The part before `:` must be a plain name, not a pattern like `(a, b)`.
        let Pat::Ident(pat_ident) = &*pat_type.pat else {
            return syn::Error::new_spanned(&pat_type.pat, "#[tool] parameters must be plain names")
                .to_compile_error()
                .into();
        };
        arg_idents.push(pat_ident.ident.clone());
        arg_names.push(pat_ident.ident.to_string());
        arg_types.push(pat_type.ty.clone());
    }

    // 5. Build the struct name: `read_file` -> `ReadFileTool`.
    let struct_name = format_ident!("{}Tool", to_pascal_case(&fn_name.to_string()));
    let name_str = fn_name.to_string();
    let vis = &func.vis; // reuse the function's visibility (`pub` or private)

    // 6. Write the output code. `quote!` is a template: `#x` inserts a value,
    //    and `#( ... )*` repeats once per item in a list (like a loop).
    //    This code is pasted into the *main* crate, so `crate::` means the
    //    harness crate there, and `::serde_json` must be its dependency.
    let output = quote! {
        #func

        #vis struct #struct_name;

        impl crate::llm::tools::Tool for #struct_name {
            fn name(&self) -> &str {
                #name_str
            }

            fn description(&self) -> &str {
                #description
            }

            fn parameters(&self) -> ::serde_json::Value {
                let mut properties = ::serde_json::Map::new();
                #(
                    properties.insert(
                        #arg_names.to_string(),
                        ::serde_json::json!({
                            "type": <#arg_types as crate::llm::tools::ToolParam>::json_type()
                        }),
                    );
                )*
                ::serde_json::json!({
                    "type": "object",
                    "properties": properties,
                    "required": [ #( #arg_names ),* ]
                })
            }

            fn call(&self, args: &::serde_json::Value) -> Result<String, String> {
                // One `let` per parameter: pull it out of the JSON by name.
                #(
                    let #arg_idents = <#arg_types as crate::llm::tools::ToolParam>::from_json(&args[#arg_names])
                        .ok_or_else(|| format!("missing or invalid argument `{}`", #arg_names))?;
                )*
                // Then call the real function with them.
                Ok(#fn_name( #( #arg_idents ),* ))
            }
        }
    };

    output.into()
}

/// `read_file` -> `ReadFile`
fn to_pascal_case(snake: &str) -> String {
    snake
        .split('_')
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                None => String::new(),
            }
        })
        .collect()
}
