use proc_macro::{TokenStream};
use quote::quote;
use syn::{parse_macro_input, DeriveInput};

#[proc_macro_derive(Transaction, attributes(transaction))]
pub fn derive_transaction(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = input.ident;
    let generics = input.generics;
    let (impl_generics, ty_generics, where_clause) = generics.split_for_impl();
    // Читаем атрибут #[transaction("...")]
    let mut kind = "";
    for attr in &input.attrs {
        if attr.path().is_ident("transaction") {
            if let Ok(meta) = attr.parse_args::<syn::LitStr>() {
                let val = meta.value();
                if val == "compare" {
                    kind = "compare";
                } else if val == "readpath" {
                    kind = "readpath";
                } else if val == "readsource" {
                    kind = "readsource";
                } else if val == "writesource" {
                    kind = "writesource";
                }
            }
        }
    }
    let body = match kind {
        "compare" => quote! {
            let mut result: String = String::new();
            if storage.ops.len() != storage.ops2.len() {
                result = format!("Списки транзакций имеют разную длину {} {}", storage.ops.len(), storage.ops2.len());
                storage.result.push_str(&result);
                println!("{}", result);
                Ok(())
        } else {
            let mut i = 0;
            for (op1, op2) in storage.ops.iter().zip(storage.ops2.iter()) {
                i += 1;
                result = compare_operation(op1, op2, &i);
                if result != "OK" {
                    break;
                }
            }
            storage.result.push_str(&result);
            println!("{}", result);
            Ok(())
        }
        },
        "readpath" => quote! {
            match read_operations_file(self.path.as_ref()) {
            Ok(operations) => {
                if storage.ops.len() == 0 {
                    storage.ops = operations;
                        Ok(())
                } else {
                    storage.ops2 = operations;
                        Ok(())
                }
            },
            Err(err) => Err(err),
        }
        },
        "readsource" => quote! {
            match read_operations(&mut self.input, &self.format_from) {
                Ok(ops) => {
                    storage.ops = ops;
                    Ok(())
                }
                Err(e) => Err(e),
        }
        },
        "writesource" => quote! {
            let result = write_operations(&mut self.output, &self.format_to, &storage.ops);
            storage.ops.clear();
            result
        },
        _ => panic!("Неизвестный тип транзакции: {}", kind),
    };

    let expanded = quote! {
        impl #impl_generics Transaction for #name #ty_generics #where_clause {
            fn apply(&mut self, storage: &mut Metadata) -> Result<(), CustomError> {
                #body
            }
        }
    };

    TokenStream::from(expanded)
}