from pathlib import Path
import struct,json
b=Path(r'D:\NFS MW\Need for Speed Most Wanted 2005\TRACKS\L2RA.BUN').read_bytes();at=1237584;n=struct.unpack_from('<I',b,at+4)[0]
rows=[]
for i in range(n):
 p=at+16+i*48;raw=b[p:p+48];h=struct.unpack_from('<24h',raw);r={'index':i,'file_offset':p,'quaternion':list(h[:4]),'translation':list(h[4:7]),'flags':f'{h[7]:04x}','half_extents':list(h[8:11]),'child_count':raw[22],'point_list_index':struct.unpack_from('<b',raw,23)[0],'center':list(h[12:15]),'child_link':h[15],'marker':f'{struct.unpack_from("<I",raw,40)[0]:08x}'};rows.append(r)
tailstart=at+16+n*48;tailend=1237568+1000+8;tail=b[tailstart:tailend];count=struct.unpack_from('<I',tail)[0];cursor=16;lists=[]
for i in range(count):
 cnt=struct.unpack_from('<I',tail,cursor)[0];header=tail[cursor:cursor+16].hex();cursor+=16
 pts=[list(struct.unpack_from('<4f',tail,cursor+j*16)) for j in range(cnt)];lists.append({'index':i,'header_hex':header,'points':pts});cursor+=cnt*16
out={'key':'761d32e0','source':'TRACKS/L2RA.BUN','chunk_offset':1237568,'header_offset':at,'records':rows,'tail_start':tailstart,'point_lists':lists,'trailing_hex':tail[cursor:].hex()}
Path('analysis/m6.3/full-prop-coverage/followup/tire-pile-collision.json').write_text(json.dumps(out,indent=2))
print(json.dumps({'records':rows,'point_counts':[len(x['points']) for x in lists],'remaining':len(tail)-cursor},indent=2))
