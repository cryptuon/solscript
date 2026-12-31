use crate::{ContractDef, ContractMember};
use std::collections::HashMap;

impl ContractDef {
    /// Resolve local contracts in constructor order, including self, and check
    /// that their members can be flattened into a single Anchor program.
    pub fn linearized<'a>(
        &'a self,
        lookup: impl Fn(&str) -> Option<&'a ContractDef>,
    ) -> Result<Vec<&'a ContractDef>, String> {
        let mut order = self.c3(&lookup, &mut HashMap::new())?;
        order.reverse();
        let mut functions = HashMap::new();
        for contract in &order {
            for member in &contract.members {
                match member {
                    ContractMember::Function(f) => {
                        let params = f
                            .params
                            .iter()
                            .map(|p| p.ty.name())
                            .collect::<Vec<_>>()
                            .join(", ");
                        let name = f.name.name.as_str();
                        if let Some((base, previous)) =
                            functions.insert(name, (&contract.name.name, params.clone()))
                        {
                            if previous != params {
                                return Err(format!("Unsupported overloads: {base}.{name}({previous}) and {}.{name}({params})", contract.name.name));
                            }
                        }
                    }
                    ContractMember::Constructor(c) => {
                        if contract.name.name != self.name.name && !c.params.is_empty() {
                            return Err(format!(
                                "Base constructor {} requires arguments",
                                contract.name.name
                            ));
                        }
                        for m in &c.modifiers {
                            if !m.args.is_empty()
                                && order.iter().any(|b| b.name.name == m.name.name)
                            {
                                return Err(format!(
                                    "Unsupported base constructor arguments for {}",
                                    m.name.name
                                ));
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
        Ok(order)
    }

    // Solidity gives the rightmost base highest precedence. Merge its
    // most-derived-first order first, preserving every parent's ordering.
    fn c3<'a>(
        &'a self,
        lookup: &impl Fn(&str) -> Option<&'a ContractDef>,
        cache: &mut HashMap<&'a str, Option<Vec<&'a ContractDef>>>,
    ) -> Result<Vec<&'a ContractDef>, String> {
        let name = self.name.name.as_str();
        if let Some(entry) = cache.get(name) {
            return entry
                .clone()
                .ok_or_else(|| format!("Inheritance cycle at {name}"));
        }
        cache.insert(name, None);
        let bases: Vec<_> = self
            .bases
            .iter()
            .rev()
            .filter_map(|b| lookup(b.name()))
            .collect();
        let mut lists = Vec::new();
        for base in &bases {
            lists.push(base.c3(lookup, cache)?);
        }
        lists.push(bases);
        let mut lists: Vec<_> = lists.iter().map(Vec::as_slice).collect();
        let mut order = vec![self];
        loop {
            lists.retain(|list| !list.is_empty());
            if lists.is_empty() {
                break;
            }
            let next = lists
                .iter()
                .map(|list| list[0])
                .find(|head| {
                    !lists
                        .iter()
                        .any(|list| list[1..].iter().any(|c| c.name.name == head.name.name))
                })
                .ok_or_else(|| format!("Cannot linearize inheritance of {name}"))?;
            order.push(next);
            for list in &mut lists {
                if list[0].name.name == next.name.name {
                    *list = &list[1..];
                }
            }
        }
        cache.insert(name, Some(order.clone()));
        Ok(order)
    }
}
