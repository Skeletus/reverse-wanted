"""Create readable pseudocode files and an index from saved REA MCP responses."""
import json
import argparse
import os
from pathlib import Path

root=Path(__file__).resolve().parents[1]
parser=argparse.ArgumentParser(description=__doc__)
parser.add_argument('--responses',type=Path,default=root/'analysis'/'rea')
parser.add_argument('--output',type=Path,default=root/'analysis'/'pseudocode')
parser.add_argument('--index',type=Path,default=root/'analysis'/'function-index.json')
args=parser.parse_args()
out=args.output
out.mkdir(parents=True,exist_ok=True)
entries=[]
for path in sorted(args.responses.glob('*.json')):
    response=json.loads(path.read_text(encoding='utf8'))
    evidence=response.get('structuredContent')
    if evidence is None:
        for item in response.get('content',[]):
            if item.get('type')=='text':
                try: evidence=json.loads(item['text'])
                except ValueError: pass
                break
    if not evidence or evidence.get('operation')!='analyze_function':
        continue
    value=evidence['normalized_result']
    proc=value['procedure']
    filename=f"{proc['address']}.c"
    header=(f"/* Ghidra decompiler output; not original source or buildable reconstruction.\n"
            f" * Evidence: {evidence['evidence_id']}\n"
            f" * Target SHA256: {evidence['subject']['digest']['sha256']}\n"
            f" * Original function identity: {proc['name']} at {proc['address']}\n"
            f" * Full response: {os.path.relpath(path,out)}\n */\n")
    (out/filename).write_text(header+value['pseudocode'],encoding='utf8')
    entries.append({'address':proc['address'],'name':proc['name'],'evidence_id':evidence['evidence_id'],
                    'body':proc['body'],'pseudocode':filename,'response':path.name,
                    'callees':[{'address':p['address'],'name':p['name']} for p in value.get('callees',[])],
                    'callers':[{'address':p['address'],'name':p['name']} for p in value.get('callers',[])],
                    'limitations':value.get('limitations',[])})
args.index.write_text(json.dumps(entries,indent=2),encoding='utf8')
print(json.dumps({'exported_functions':len(entries),'output':str(out)}))
