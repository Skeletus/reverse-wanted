// Targeted, read-only executable exports. Do not run whole-program analysis.
import ghidra.app.script.GhidraScript;
import ghidra.app.decompiler.DecompInterface;
import ghidra.program.model.listing.Function;
import java.io.PrintWriter;
import java.io.File;

public class NativeTunnel extends GhidraScript {
    public void run() throws Exception {
        String[] args = getScriptArgs();
        DecompInterface decompiler = new DecompInterface();
        decompiler.openProgram(currentProgram);
        for (int i=1;i<args.length;i++) {
            var address=toAddr(args[i]);
            disassemble(address);
            Function function=getFunctionAt(address);
            if (function==null) function=createFunction(address,"Tunnel_"+args[i]);
            var result=decompiler.decompileFunction(function,45,monitor);
            try (var writer=new PrintWriter(new File(args[0],args[i]+".txt"))) {
                writer.println("Input: "+currentProgram.getExecutablePath());
                writer.println("SHA256: "+currentProgram.getExecutableSHA256());
                writer.println("Targeted disassembly/decompilation; no auto-analysis; static evidence only.");
                writer.println(result.decompileCompleted()?result.getDecompiledFunction().getC():result.getErrorMessage());
            }
        }
        decompiler.dispose();
    }
}
