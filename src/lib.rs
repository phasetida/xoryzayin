//! xoryzayin
//!
//! nofyso的测试工具
//! 本仓库主要包含测试相关的过程宏
//!

#![deny(missing_docs)]
#![deny(clippy::pedantic)]
#![deny(warnings)]

use std::fs;

use proc_macro2::{Ident, Span, TokenStream};
use quote::{TokenStreamExt, quote};
use syn::{Expr, ExprLit, Lit, parse2};
use walkdir::WalkDir;

/// 从文件读取内容，并生成测试mod以及测试函数
///
/// # Example
/// ```
/// # use xoryzayin::test_from_files;
/// #[test_from_files("Cargo.toml")]
/// fn test_toml(str: String) {
///     assert_eq!(str.contains("[package]"), true);
///     assert_eq!(str.contains("not exist"), false);
/// }
/// ```
/// # Panics
/// `no file name specified`
/// 没有指定文件名
/// `failed to parse the function`
/// 目标函数签名错误
#[proc_macro_attribute]
pub fn test_from_files(
    attr: proc_macro::TokenStream,
    input: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    let input = TokenStream::from(input);
    let attr = TokenStream::from(attr);
    let attrs: syn::Expr = parse2(attr.clone()).expect("no file name specified");
    let Expr::Lit(ExprLit {
        lit: Lit::Str(file_name),
        ..
    }) = attrs
    else {
        panic!();
    };
    let file_name = file_name.value();
    let item_fn: syn::ItemFn = parse2(input.clone()).expect("failed to parse the function");
    let prefix = item_fn.sig.ident;
    let tss = WalkDir::new(".")
        .into_iter()
        .map(Result::unwrap)
        .filter(|it| it.file_name() == file_name.as_str())
        .map(|it| fs::read_to_string(it.into_path()))
        .map(Result::unwrap)
        .enumerate()
        .map(|(i, it)| {
            let ident = Ident::new(&format!("{prefix}_{i}"), Span::call_site());
            quote! {
                #[test]
                pub fn #ident(){
                    #prefix(#it.to_string());
                }
            }
        })
        .fold(TokenStream::new(), |mut ts, it| {
            ts.append_all(it);
            ts
        });
    quote! {
        #[cfg(test)]
        mod #prefix {
            #[allow(unused)]
            #input
            #tss
        }
    }
    .into()
}
