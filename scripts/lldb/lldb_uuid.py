import lldb
import uuid


def uuid_summary(valobj, internal_dict):
    raw = valobj.GetNonSyntheticValue()
    error = lldb.SBError()
    data = raw.GetData().ReadRawData(error, 0, 16)
    if not error.Success() or data is None or len(data) != 16:
        return "<unreadable>"
    return str(uuid.UUID(bytes=bytes(data)))


def __lldb_init_module(debugger, internal_dict):
    debugger.HandleCommand(
        'type summary add -x "^uuid::Uuid$" -F lldb_uuid.uuid_summary'
    )
    debugger.HandleCommand(
        'type summary add -x "^conctr_core::workspaces::WorkspaceId$" -F lldb_uuid.uuid_summary'
    )
