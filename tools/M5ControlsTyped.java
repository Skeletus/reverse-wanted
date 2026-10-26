// @category NFSMW
import ghidra.program.model.listing.*;
import ghidra.program.model.data.*;
import ghidra.program.model.symbol.SourceType;
import java.util.*;
public class M5ControlsTyped extends M5WheelTyped {
    private void sig(String address,String convention,DataType ret,DataType...types)throws Exception{
        Function function=getFunctionAt(toAddr(address));if(function==null)return;
        ArrayList<Variable> params=new ArrayList<>();
        for(int i=convention.equals("__thiscall")?1:0;i<types.length;i++)params.add(new ParameterImpl("arg"+i,types[i],currentProgram));
        function.updateFunction(convention,new ReturnParameterImpl(ret,currentProgram),params,Function.FunctionUpdateType.DYNAMIC_STORAGE_ALL_PARAMS,true,SourceType.USER_DEFINED);
    }
    protected void configureTypes()throws Exception{
        super.configureTypes();DataType p=new PointerDataType(VoidDataType.dataType,4),f=FloatDataType.dataType,v=VoidDataType.dataType;
        sig("0x69ebf0","__thiscall",f,p,f);
        sig("0x68ef10","__cdecl",f,f,f,f,f,f);
        sig("0x6a9760","__thiscall",v,p,p);
        sig("0x6a9b40","__thiscall",v,p,p);
        sig("0x68ef10","__cdecl",f,f,f,f,f,f);
    }
    protected String typeNotes(){return "Controls ECX auto-this, RET stack purge, x87 floating returns refined in tools/M5ControlsTyped.java; assembly remains authoritative.";}
}
