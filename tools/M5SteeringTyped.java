// @category NFSMW
import ghidra.program.model.listing.*;
import ghidra.program.model.data.*;
import ghidra.program.model.symbol.SourceType;
import java.util.*;
public class M5SteeringTyped extends M5Focused {
    private void signature(String address, String convention, DataType ret, DataType... types) throws Exception {
        Function f = getFunctionAt(toAddr(address)); if(f==null)return;
        ArrayList<Variable> params=new ArrayList<>();
        for(int i=convention.equals("__thiscall")?1:0;i<types.length;i++)params.add(new ParameterImpl("arg"+i,types[i],currentProgram));
        f.updateFunction(convention,new ReturnParameterImpl(ret,currentProgram),params,Function.FunctionUpdateType.DYNAMIC_STORAGE_ALL_PARAMS,true,SourceType.USER_DEFINED);
    }
    protected void configureTypes() throws Exception {
        DataType p=new PointerDataType(VoidDataType.dataType,4),f=FloatDataType.dataType,i=IntegerDataType.dataType,v=VoidDataType.dataType;
        signature("0x69e820","__thiscall",f,p,p);
        signature("0x68e9e0","__thiscall",f,p,p,i);
        signature("0x68ec70","__thiscall",f,p,p);
        signature("0x6533b0","__thiscall",f,p,f);
        signature("0x653d10","__thiscall",v,p,f,f);
        signature("0x401d10","__cdecl",f,f);
        signature("0x401d70","__cdecl",f,f,f,f);
    }
    protected String typeNotes(){return "Assembly-supported ECX auto-this and x87 return signatures from tools/M5SteeringTyped.java; semantic parameter names inferred.";}
}
