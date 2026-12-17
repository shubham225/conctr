import lldb

def bytes_summary(valobj, internal_dict):
    raw = valobj.GetNonSyntheticValue()
    length = raw.GetChildMemberWithName("len").GetValueAsUnsigned()
    if length == 0:
        return '""'
    address = raw.GetChildMemberWithName("ptr").GetValueAsUnsigned()
    error = lldb.SBError()
    data = raw.GetProcess().ReadMemory(address, min(length, 200), error)
    if not error.Success():
        return "<unreadable>"
    return repr(data.decode("utf-8", "replace"))

def __lldb_init_module(debugger, internal_dict):
    debugger.HandleCommand('type summary add -x "^bytes::bytes::Bytes$" -F lldb_bytes.bytes_summary')
