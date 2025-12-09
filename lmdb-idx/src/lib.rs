use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, Data, DeriveInput, Fields, Lit, Meta, Type};

#[proc_macro_derive(Indexed, attributes(index, primary_key))]
pub fn indexed_derive(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;

    let mut primary_key_field = None;
    let mut primary_key_type = None;
    let mut indexed_fields = Vec::new();

    if let Data::Struct(data) = &input.data {
        if let Fields::Named(fields) = &data.fields {
            for field in &fields.named {
                let field_name = field.ident.as_ref().unwrap();
                let field_type = &field.ty;

                // check for primary_key attribute
                for attr in &field.attrs {
                    if attr.path().is_ident("primary_key") {
                        primary_key_field = Some(field_name.clone());
                        primary_key_type = Some(field_type.clone());
                    }

                    // check for index attribute
                    if attr.path().is_ident("index") {
                        let index_name = if let Ok(Meta::NameValue(meta)) = attr.parse_args() {
                            if let syn::Expr::Lit(expr_lit) = &meta.value {
                                if let Lit::Str(lit_str) = &expr_lit.lit {
                                    lit_str.value()
                                } else {
                                    format!("{}_index", field_name)
                                }
                            } else {
                                format!("{}_index", field_name)
                            }
                        } else {
                            format!("{}_index", field_name)
                        };

                        indexed_fields.push((field_name.clone(), field_type.clone(), index_name));
                    }
                }
            }
        }
    }

    let primary_key_field = primary_key_field.expect("No #[primary_key] attribute found");
    let primary_key_type = primary_key_type.expect("No primary key type found");

    // get the heed type for a field
    let get_heed_type = |ty: &Type| -> proc_macro2::TokenStream {
        let ty_str = quote!(#ty).to_string();
        if ty_str == "u32" {
            quote! { heed::types::U32<byteorder::NativeEndian> }
        } else if ty_str == "u64" {
            quote! { heed::types::U64<byteorder::NativeEndian> }
        } else if ty_str == "i32" {
            quote! { heed::types::I32<byteorder::NativeEndian> }
        } else if ty_str == "i64" {
            quote! { heed::types::I64<byteorder::NativeEndian> }
        } else if ty_str == "String" {
            quote! { heed::types::SerdeBincode<String> }
        } else {
            quote! { heed::types::SerdeBincode<#ty> }
        }
    };

    let pk_heed_type = get_heed_type(&primary_key_type);

    let index_field_decls: Vec<_> = indexed_fields.iter().map(|(field_name, field_type, _)| {
        let index_field = quote::format_ident!("{}_idx", field_name);
        quote! {
        #index_field: heed::Database<heed::types::SerdeBincode<(#field_type, #primary_key_type)>, heed::types::Unit>
    }
    }).collect();

    // index initialization
    let index_inits: Vec<_> = indexed_fields.iter().map(|(field_name, _, index_name)| {
        let index_field = quote::format_ident!("{}_idx", field_name);
        quote! {
            let #index_field = env.create_database(&mut wtxn, Some(#index_name))?;
        }
    }).collect();

    // index field names
    let index_field_names: Vec<_> = indexed_fields.iter().map(|(field_name, _, _)| {
        quote::format_ident!("{}_idx", field_name)
    }).collect();

    // insert index updates - use composite key
    let insert_index_updates: Vec<_> = indexed_fields.iter().map(|(field_name, _, _)| {
        let index_field = quote::format_ident!("{}_idx", field_name);
        quote! {
            self.#index_field.put(
                &mut wtxn,
                &(entity.#field_name.clone(), entity.#primary_key_field.clone()),
                &()
            )?;
        }
    }).collect();

    // delete index cleanup - use composite key
    let delete_index_cleanup: Vec<_> = indexed_fields.iter().map(|(field_name, _, _)| {
        let index_field = quote::format_ident!("{}_idx", field_name);
        quote! {
            self.#index_field.delete(
                &mut wtxn,
                &(old_entity.#field_name.clone(), old_entity.#primary_key_field.clone())
            )?;
        }
    }).collect();

    // generate query methods - find first by index
    let query_methods: Vec<_> = indexed_fields.iter().map(|(field_name, field_type, _)| {
        let method_name = quote::format_ident!("find_by_{}", field_name);
        let index_field = quote::format_ident!("{}_idx", field_name);

        quote! {
            pub fn #method_name(&self, value: &#field_type) -> Result<Option<#name>, Box<dyn std::error::Error>> {
                let rtxn = self.env.read_txn()?;
                for result in self.#index_field.iter(&rtxn)? {
                    let ((idx_value, pk), _) = result?;
                    if &idx_value == value {
                        return Ok(self.main_db.get(&rtxn, &pk)?);
                    }
                }

                Ok(None)
            }
        }
    }).collect();

    // generate query all methods for indexed fields
    let query_all_methods: Vec<_> = indexed_fields.iter().map(|(field_name, field_type, _)| {
        let method_name = quote::format_ident!("find_all_by_{}", field_name);
        let index_field = quote::format_ident!("{}_idx", field_name);

        quote! {
            pub fn #method_name(&self, value: &#field_type) -> Result<Vec<#name>, Box<dyn std::error::Error>> {
                let rtxn = self.env.read_txn()?;
                let mut results = Vec::new();

                for result in self.#index_field.iter(&rtxn)? {
                    let ((idx_value, pk), _) = result?;
                    if &idx_value == value {
                        if let Some(entity) = self.main_db.get(&rtxn, &pk)? {
                            results.push(entity);
                        }
                    }
                }

                Ok(results)
            }
        }
    }).collect();

    let num_dbs = indexed_fields.len() as u32 + 1;

    let expanded = quote! {
        paste::paste! {
            pub struct [<#name Database>] {
                env: heed::Env,
                main_db: heed::Database<#pk_heed_type, heed::types::SerdeBincode<#name>>,
                #(#index_field_decls,)*
            }

            impl [<#name Database>] {
                pub fn new(path: &str) -> Result<Self, Box<dyn std::error::Error>> {
                    std::fs::create_dir_all(path).ok();

                    let env = unsafe {
                        heed::EnvOpenOptions::new()
                            .map_size(100 * 1024 * 1024)
                            .max_dbs(#num_dbs)
                            .open(path)?
                    };

                    let mut wtxn = env.write_txn()?;
                    let main_db = env.create_database(&mut wtxn, Some(stringify!(#name)))?;
                    #(#index_inits)*
                    wtxn.commit()?;

                    Ok(Self {
                        env,
                        main_db,
                        #(#index_field_names,)*
                    })
                }

                pub fn insert(&self, entity: #name) -> Result<(), Box<dyn std::error::Error>> {
                    let mut wtxn = self.env.write_txn()?;

                    self.main_db.put(&mut wtxn, &entity.#primary_key_field, &entity)?;
                    #(#insert_index_updates)*

                    wtxn.commit()?;
                    Ok(())
                }

                pub fn update(&self, entity: #name) -> Result<(), Box<dyn std::error::Error>> {
                    let mut wtxn = self.env.write_txn()?;
                    if let Some(old_entity) = self.main_db.get(&wtxn, &entity.#primary_key_field)? {
                        #(#delete_index_cleanup)*
                    }

                    self.main_db.put(&mut wtxn, &entity.#primary_key_field, &entity)?;
                    #(#insert_index_updates)*

                    wtxn.commit()?;
                    Ok(())
                }

                pub fn delete(&self, pk: &#primary_key_type) -> Result<(), Box<dyn std::error::Error>> {
                    let mut wtxn = self.env.write_txn()?;
                    if let Some(old_entity) = self.main_db.get(&wtxn, pk)? {
                        #(#delete_index_cleanup)*
                        self.main_db.delete(&mut wtxn, pk)?;
                    }

                    wtxn.commit()?;
                    Ok(())
                }

                pub fn get(&self, pk: &#primary_key_type) -> Result<Option<#name>, Box<dyn std::error::Error>> {
                    let rtxn = self.env.read_txn()?;
                    Ok(self.main_db.get(&rtxn, pk)?)
                }

                #(#query_methods)*
                #(#query_all_methods)*
            }
        }
    };

    TokenStream::from(expanded)
}
