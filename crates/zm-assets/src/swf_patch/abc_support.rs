//! Shared bytecode inspection helpers for guarded presentation patches.

use super::{AbcReader, AbcWriter};
use swf::{
    avm2::types::{AbcFile, Index, Multiname, Namespace, Op},
    extensions::ReadSwfExt,
};

fn string(abc: &AbcFile, index: Index<String>) -> Option<&[u8]> {
    if index.0 == 0 {
        Some(b"")
    } else {
        abc.constant_pool
            .strings
            .get(index.0 as usize - 1)
            .map(Vec::as_slice)
    }
}

pub(super) fn qualified(
    abc: &AbcFile,
    index: Index<Multiname>,
    package: &[u8],
    name: &[u8],
) -> bool {
    let Some(Multiname::QName {
        namespace,
        name: local,
    }) = index
        .0
        .checked_sub(1)
        .and_then(|i| abc.constant_pool.multinames.get(i as usize))
    else {
        return false;
    };
    let Some(Namespace::Package(ns)) = namespace
        .0
        .checked_sub(1)
        .and_then(|i| abc.constant_pool.namespaces.get(i as usize))
    else {
        return false;
    };
    string(abc, *ns) == Some(package) && string(abc, *local) == Some(name)
}

pub(super) fn refers_to(
    abc: &AbcFile,
    lookup: Index<Multiname>,
    declared: Index<Multiname>,
) -> bool {
    if lookup == declared {
        return true;
    }
    let pool = &abc.constant_pool;
    let Some(Multiname::QName { namespace, name }) = declared
        .0
        .checked_sub(1)
        .and_then(|i| pool.multinames.get(i as usize))
    else {
        return false;
    };
    let Some(Multiname::Multiname {
        namespace_set,
        name: lookup_name,
    }) = lookup
        .0
        .checked_sub(1)
        .and_then(|i| pool.multinames.get(i as usize))
    else {
        return false;
    };
    string(abc, *name) == string(abc, *lookup_name)
        && namespace_set
            .0
            .checked_sub(1)
            .and_then(|i| pool.namespace_sets.get(i as usize))
            .is_some_and(|set| set.contains(namespace))
}

pub(super) fn read_ops(code: &[u8]) -> Option<Vec<(usize, usize, Op)>> {
    let mut reader = AbcReader::new(code);
    let mut ops = Vec::new();
    while !reader.as_slice().is_empty() {
        let start = code.len() - reader.as_slice().len();
        let op = reader.read_op().ok()?;
        ops.push((start, code.len() - reader.as_slice().len(), op));
    }
    Some(ops)
}

pub(super) fn encode(ops: &[Op]) -> (Vec<u8>, Vec<usize>) {
    let mut code = Vec::new();
    let mut ends = Vec::new();
    for op in ops {
        AbcWriter::new(&mut code)
            .write_op(op)
            .expect("write opcode to Vec");
        ends.push(code.len());
    }
    (code, ends)
}
