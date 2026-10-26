// @category NFSMW
import ghidra.program.model.listing.*;
import ghidra.program.model.data.*;
import ghidra.program.model.symbol.SourceType;
import java.util.*;
public class M5CameraTyped extends M5Focused {
    private void signature(String address,String convention,DataType ret,DataType... types) throws Exception {
        Function f=getFunctionAt(toAddr(address)); if(f==null)return;
        ArrayList<Variable> params=new ArrayList<>();
        for(int n=convention.equals("__thiscall")?1:0;n<types.length;n++)params.add(new ParameterImpl("arg"+n,types[n],currentProgram));
        f.updateFunction(convention,new ReturnParameterImpl(ret,currentProgram),params,Function.FunctionUpdateType.DYNAMIC_STORAGE_ALL_PARAMS,true,SourceType.USER_DEFINED);
    }
    protected void configureTypes() throws Exception {
        DataType p=new PointerDataType(VoidDataType.dataType,4),f=FloatDataType.dataType,i=IntegerDataType.dataType,v=VoidDataType.dataType;
        signature("0x47d3c0","__thiscall",v,p,f);
        signature("0x4713c0","__thiscall",p,p,i);
        signature("0x46f2b0","__thiscall",v,p,p,f);
        signature("0x46f410","__thiscall",v,p,p,f);
        signature("0x47cdd0","__thiscall",v,p,p);
        signature("0x478b70","__thiscall",v,p,p);
        signature("0x651980","__thiscall",v,p,f,f,f);
        signature("0x6513c0","__thiscall",v,p,f,f,f);
        signature("0x651790","__thiscall",v,p,p);
        signature("0x47cf00","__thiscall",v,p,p,p,p,i);
        signature("0x46b1f0","__thiscall",v,p,p,i);
        signature("0x46b410","__thiscall",v,p,p);
        signature("0x46ab60","__thiscall",v,p,p,p,p,f);
        signature("0x46ae40","__cdecl",v,p,p,p);
        signature("0x47ce80","__thiscall",v,p,p);
        signature("0x46f4a0","__thiscall",v,p,p,f);
        signature("0x653790","__thiscall",f,p,f);
        signature("0x45db30","__cdecl",f,i);
        signature("0x45dbf0","__cdecl",f,i);
        signature("0x45ded0","__cdecl",i,f,f);
        signature("0x45f640","__cdecl",v,p,p,p,f);
        signature("0x45f490","__cdecl",v,p,p);
        signature("0x45ed10","__cdecl",v,p,p,p);
        signature("0x45ed20","__cdecl",v,p,p,p);
    }
    protected String typeNotes(){return "Assembly-supported ECX auto-this / stack argument counts and float widths from camera constructor and callers; semantics remain analyst inferences.";}
}
