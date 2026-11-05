
D:/NFS MW/Need for Speed Most Wanted 2005/speed.exe:     file format pei-i386


Disassembly of section .text:

0067bd10 <.text+0x27ad10>:
  67bd10:	00 c7                	add    bh,al
  67bd12:	46                   	inc    esi
  67bd13:	2c 58                	sub    al,0x58
  67bd15:	9e                   	sahf
  67bd16:	8a 00                	mov    al,BYTE PTR [eax]
  67bd18:	c7 46 34 d8 9d 8a 00 	mov    DWORD PTR [esi+0x34],0x8a9dd8
  67bd1f:	c7 46 40 cc 9d 8a 00 	mov    DWORD PTR [esi+0x40],0x8a9dcc
  67bd26:	c7 86 94 00 00 00 b0 	mov    DWORD PTR [esi+0x94],0x8a9db0
  67bd2d:	9d 8a 00 
  67bd30:	c7 86 9c 00 00 00 a8 	mov    DWORD PTR [esi+0x9c],0x8a9da8
  67bd37:	9d 8a 00 
  67bd3a:	c7 07 90 9d 8a 00    	mov    DWORD PTR [edi],0x8a9d90
  67bd40:	89 ae f0 00 00 00    	mov    DWORD PTR [esi+0xf0],ebp
  67bd46:	75 09                	jne    0x67bd51
  67bd48:	8b ce                	mov    ecx,esi
  67bd4a:	e8 a1 bb ff ff       	call   0x6778f0
  67bd4f:	eb 22                	jmp    0x67bd73
  67bd51:	8b 4d 2c             	mov    ecx,DWORD PTR [ebp+0x2c]
  67bd54:	51                   	push   ecx
  67bd55:	e8 36 7f 0a 00       	call   0x723c90
  67bd5a:	83 c4 04             	add    esp,0x4
  67bd5d:	85 c0                	test   eax,eax
  67bd5f:	74 0b                	je     0x67bd6c
  67bd61:	80 48 04 10          	or     BYTE PTR [eax+0x4],0x10
  67bd65:	8b c8                	mov    ecx,eax
  67bd67:	e8 b4 cb 0a 00       	call   0x728920
  67bd6c:	c6 86 ec 00 00 00 00 	mov    BYTE PTR [esi+0xec],0x0
  67bd73:	a1 7c 61 92 00       	mov    eax,ds:0x92617c
  67bd78:	8b 4c 24 10          	mov    ecx,DWORD PTR [esp+0x10]
  67bd7c:	40                   	inc    eax
  67bd7d:	5f                   	pop    edi
  67bd7e:	a3 7c 61 92 00       	mov    ds:0x92617c,eax
  67bd83:	8b c6                	mov    eax,esi
  67bd85:	5e                   	pop    esi
  67bd86:	64 89 0d 00 00 00 00 	mov    DWORD PTR fs:0x0,ecx
  67bd8d:	5d                   	pop    ebp
  67bd8e:	83 c4 10             	add    esp,0x10
  67bd91:	c2 10 00             	ret    0x10
  67bd94:	cc                   	int3
  67bd95:	cc                   	int3
  67bd96:	cc                   	int3
  67bd97:	cc                   	int3
  67bd98:	cc                   	int3
  67bd99:	cc                   	int3
  67bd9a:	cc                   	int3
  67bd9b:	cc                   	int3
  67bd9c:	cc                   	int3
  67bd9d:	cc                   	int3
  67bd9e:	cc                   	int3
  67bd9f:	cc                   	int3
  67bda0:	8a 81 b8 00 00 00    	mov    al,BYTE PTR [ecx+0xb8]
  67bda6:	84 c0                	test   al,al
  67bda8:	75 15                	jne    0x67bdbf
  67bdaa:	e8 01 e2 06 00       	call   0x6e9fb0
  67bdaf:	84 c0                	test   al,al
  67bdb1:	74 0c                	je     0x67bdbf
  67bdb3:	32 c0                	xor    al,al
  67bdb5:	33 c9                	xor    ecx,ecx
  67bdb7:	84 c0                	test   al,al
  67bdb9:	0f 94 c1             	sete   cl
  67bdbc:	8a c1                	mov    al,cl
  67bdbe:	c3                   	ret
  67bdbf:	b0 01                	mov    al,0x1
  67bdc1:	33 c9                	xor    ecx,ecx
  67bdc3:	84 c0                	test   al,al
  67bdc5:	0f 94 c1             	sete   cl
  67bdc8:	8a c1                	mov    al,cl
  67bdca:	c3                   	ret
  67bdcb:	cc                   	int3
  67bdcc:	cc                   	int3
  67bdcd:	cc                   	int3
  67bdce:	cc                   	int3
  67bdcf:	cc                   	int3
  67bdd0:	8b 41 0c             	mov    eax,DWORD PTR [ecx+0xc]
  67bdd3:	85 c0                	test   eax,eax
  67bdd5:	74 10                	je     0x67bde7
  67bdd7:	8b 40 34             	mov    eax,DWORD PTR [eax+0x34]
  67bdda:	23 44 24 04          	and    eax,DWORD PTR [esp+0x4]
  67bdde:	f7 d8                	neg    eax
  67bde0:	1b c0                	sbb    eax,eax
  67bde2:	f7 d8                	neg    eax
  67bde4:	c2 04 00             	ret    0x4
  67bde7:	8b 4c 24 04          	mov    ecx,DWORD PTR [esp+0x4]
  67bdeb:	33 c0                	xor    eax,eax
  67bded:	23 c1                	and    eax,ecx
  67bdef:	f7 d8                	neg    eax
  67bdf1:	1b c0                	sbb    eax,eax
  67bdf3:	f7 d8                	neg    eax
  67bdf5:	c2 04 00             	ret    0x4
  67bdf8:	cc                   	int3
  67bdf9:	cc                   	int3
  67bdfa:	cc                   	int3
  67bdfb:	cc                   	int3
  67bdfc:	cc                   	int3
  67bdfd:	cc                   	int3
  67bdfe:	cc                   	int3
  67bdff:	cc                   	int3
  67be00:	8b 41 0c             	mov    eax,DWORD PTR [ecx+0xc]
  67be03:	85 c0                	test   eax,eax
  67be05:	74 04                	je     0x67be0b
  67be07:	8b 40 30             	mov    eax,DWORD PTR [eax+0x30]
  67be0a:	c3                   	ret
  67be0b:	83 c8 ff             	or     eax,0xffffffff
  67be0e:	c3                   	ret
  67be0f:	cc                   	int3
