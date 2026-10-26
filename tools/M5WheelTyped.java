// @category NFSMW
import ghidra.program.model.listing.*;
import ghidra.program.model.data.*;
import ghidra.program.model.symbol.SourceType;
import java.util.*;

public class M5WheelTyped extends M5Focused {
    private void signature(String address, String convention, DataType ret, DataType... types) throws Exception {
        Function f = getFunctionAt(toAddr(address));
        if (f == null) return;
        ArrayList<Variable> params = new ArrayList<>();
        // Ghidra inserts the ECX auto-this parameter for __thiscall.
        for (int i=convention.equals("__thiscall") ? 1 : 0; i<types.length; i++) params.add(new ParameterImpl("arg"+i, types[i], currentProgram));
        f.updateFunction(convention, new ReturnParameterImpl(ret, currentProgram), params,
            Function.FunctionUpdateType.DYNAMIC_STORAGE_ALL_PARAMS, true, SourceType.USER_DEFINED);
    }
    protected void configureTypes() throws Exception {
        DataType p = new PointerDataType(VoidDataType.dataType,4), f=FloatDataType.dataType, i=IntegerDataType.dataType, v=VoidDataType.dataType;
        // ECX object and RET 0x14; all five stack parameters consumed as float.
        signature("0x69da90", "__thiscall", f, p,f,f,f,f,f);
        signature("0x68e370", "__thiscall", v, p,f);
        signature("0x68e220", "__thiscall", v, p,f);
        signature("0x68e2e0", "__thiscall", v, p);
        signature("0x68e180", "__thiscall", f, p,f);
        signature("0x68e090", "__thiscall", f, p,f,f);
        signature("0x6533b0", "__thiscall", f, p,f);
        signature("0x7c4b80", "__cdecl", i);
        signature("0x5c5e80", "__cdecl", f,f);
        signature("0x5cb5d0", "__cdecl", f,f,f);
        signature("0x401d10", "__cdecl", f,f);
        signature("0x401ae0", "__cdecl", f,f,f,f);
        signature("0x69e9e0", "__thiscall", v,p,p,p,p);
        signature("0x68d6a0", "__thiscall", v,p,f,p,p,p);
        signature("0x6a9b40", "__thiscall", v,p,p);
        signature("0x6aa020", "__thiscall", v,p,p);
    }
    protected String typeNotes() { return "Analyst parameter/storage refinements from ECX, RET purge, stack reads and x87 returns; semantic names remain inferred; assembly authoritative. See tools/M5WheelTyped.java."; }
}
