
D:/NFS MW/Need for Speed Most Wanted 2005/speed.exe:     file format pei-i386


Disassembly of section .text:

0067bf80 <.text+0x27af80>:
  67bf80:	53                   	push   ebx
  67bf81:	55                   	push   ebp
  67bf82:	8b e9                	mov    ebp,ecx
  67bf84:	0f bf 45 08          	movsx  eax,WORD PTR [ebp+0x8]
  67bf88:	56                   	push   esi
  67bf89:	50                   	push   eax
  67bf8a:	b9 c0 61 92 00       	mov    ecx,0x9261c0
  67bf8f:	e8 fc f8 ff ff       	call   0x67b890
  67bf94:	8b d8                	mov    ebx,eax
  67bf96:	e8 45 ce 06 00       	call   0x6e8de0
  67bf9b:	33 f6                	xor    esi,esi
  67bf9d:	d9 1b                	fstp   DWORD PTR [ebx]
  67bf9f:	66 39 75 0c          	cmp    WORD PTR [ebp+0xc],si
  67bfa3:	0f 8e 84 00 00 00    	jle    0x67c02d
  67bfa9:	57                   	push   edi
  67bfaa:	8d 7d 48             	lea    edi,[ebp+0x48]
  67bfad:	8d 49 00             	lea    ecx,[ecx+0x0]
  67bfb0:	81 fe 00 08 00 00    	cmp    esi,0x800
  67bfb6:	73 56                	jae    0x67c00e
  67bfb8:	8b 4f f4             	mov    ecx,DWORD PTR [edi-0xc]
  67bfbb:	51                   	push   ecx
  67bfbc:	e8 cf 7c 0a 00       	call   0x723c90
  67bfc1:	83 c4 04             	add    esp,0x4
  67bfc4:	85 c0                	test   eax,eax
  67bfc6:	74 0c                	je     0x67bfd4
  67bfc8:	8a 40 04             	mov    al,BYTE PTR [eax+0x4]
  67bfcb:	c0 e8 04             	shr    al,0x4
  67bfce:	f6 d0                	not    al
  67bfd0:	24 01                	and    al,0x1
  67bfd2:	75 1b                	jne    0x67bfef
  67bfd4:	8b d6                	mov    edx,esi
  67bfd6:	c1 ea 05             	shr    edx,0x5
  67bfd9:	8d 44 93 08          	lea    eax,[ebx+edx*4+0x8]
  67bfdd:	8b ce                	mov    ecx,esi
  67bfdf:	83 e1 1f             	and    ecx,0x1f
  67bfe2:	ba 01 00 00 00       	mov    edx,0x1
  67bfe7:	d3 e2                	shl    edx,cl
  67bfe9:	8b 08                	mov    ecx,DWORD PTR [eax]
  67bfeb:	0b ca                	or     ecx,edx
  67bfed:	eb 1d                	jmp    0x67c00c
  67bfef:	8b ce                	mov    ecx,esi
  67bff1:	83 e1 1f             	and    ecx,0x1f
  67bff4:	ba 01 00 00 00       	mov    edx,0x1
  67bff9:	d3 e2                	shl    edx,cl
  67bffb:	8b c6                	mov    eax,esi
  67bffd:	c1 e8 05             	shr    eax,0x5
  67c000:	8b 4c 83 08          	mov    ecx,DWORD PTR [ebx+eax*4+0x8]
  67c004:	8d 44 83 08          	lea    eax,[ebx+eax*4+0x8]
  67c008:	f7 d2                	not    edx
  67c00a:	23 ca                	and    ecx,edx
  67c00c:	89 08                	mov    DWORD PTR [eax],ecx
  67c00e:	8b 0f                	mov    ecx,DWORD PTR [edi]
  67c010:	85 c9                	test   ecx,ecx
  67c012:	74 0c                	je     0x67c020
  67c014:	8b 01                	mov    eax,DWORD PTR [ecx]
  67c016:	6a 01                	push   0x1
  67c018:	ff 10                	call   DWORD PTR [eax]
  67c01a:	c7 07 00 00 00 00    	mov    DWORD PTR [edi],0x0
  67c020:	0f bf 4d 0c          	movsx  ecx,WORD PTR [ebp+0xc]
  67c024:	46                   	inc    esi
  67c025:	83 c7 40             	add    edi,0x40
  67c028:	3b f1                	cmp    esi,ecx
  67c02a:	7c 84                	jl     0x67bfb0
  67c02c:	5f                   	pop    edi
  67c02d:	5e                   	pop    esi
  67c02e:	5d                   	pop    ebp
  67c02f:	5b                   	pop    ebx
  67c030:	c3                   	ret
  67c031:	cc                   	int3
  67c032:	cc                   	int3
  67c033:	cc                   	int3
  67c034:	cc                   	int3
  67c035:	cc                   	int3
  67c036:	cc                   	int3
  67c037:	cc                   	int3
  67c038:	cc                   	int3
  67c039:	cc                   	int3
  67c03a:	cc                   	int3
  67c03b:	cc                   	int3
  67c03c:	cc                   	int3
  67c03d:	cc                   	int3
  67c03e:	cc                   	int3
  67c03f:	cc                   	int3
