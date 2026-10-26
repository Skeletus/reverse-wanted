// Source-instruction-backed signatures for original audio shift helpers.
import ghidra.program.model.listing.*;
import ghidra.program.model.data.*;
import ghidra.program.model.symbol.SourceType;
import java.util.*;
public class M5AudioShiftTyped extends M5AudioShift {
    private void sig(String address,String convention,DataType ret,DataType...types)throws Exception{
        Function function=getFunctionAt(toAddr(address));if(function==null)return;
        ArrayList<Variable> params=new ArrayList<>();
        for(int i=convention.equals("__thiscall")?1:0;i<types.length;i++)params.add(new ParameterImpl("arg"+i,types[i],currentProgram));
        function.updateFunction(convention,new ReturnParameterImpl(ret,currentProgram),params,Function.FunctionUpdateType.DYNAMIC_STORAGE_ALL_PARAMS,true,SourceType.USER_DEFINED);
    }
    protected void configureTypes()throws Exception{
        super.configureTypes();
        DataType p=new PointerDataType(VoidDataType.dataType,4),f=FloatDataType.dataType,v=VoidDataType.dataType,i=IntegerDataType.dataType;
        for(String a:new String[]{"0x4c4db0","0x4bbae0","0x4bbb60","0x4bc0c0"})sig(a,"__thiscall",v,p,f);
        sig("0x4b02b0","__thiscall",v,p,f,f,i,i);
        sig("0x4b0320","__thiscall",v,p,f);
        sig("0x4b3860","__cdecl",v,p,p,i,f,f);
        sig("0x653790","__thiscall",f,p,f);
        sig("0x5ce2b0","__cdecl",v,p,f,p);
        sig("0x402060","__cdecl",f,f,f,f);
    }
    protected String typeNotes(){return "Original jump-table blocks plus ECX this/RET purge/x87 float helper signatures refined in M5AudioShiftTyped.java; indirect virtual calls remain unresolved and assembly is authoritative.";}
}
