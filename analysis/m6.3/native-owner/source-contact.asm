
D:/NFS MW/Need for Speed Most Wanted 2005/speed.exe:     file format pei-i386


Disassembly of section .text:

006778b0 <.text+0x2768b0>:
  6778b0:	56                   	push   esi
  6778b1:	8b f1                	mov    esi,ecx
  6778b3:	e8 d8 73 07 00       	call   0x6eec90
  6778b8:	8b 86 bc 00 00 00    	mov    eax,DWORD PTR [esi+0xbc]
  6778be:	85 c0                	test   eax,eax
  6778c0:	74 2c                	je     0x6778ee
  6778c2:	8a 8e b8 00 00 00    	mov    cl,BYTE PTR [esi+0xb8]
  6778c8:	84 c9                	test   cl,cl
  6778ca:	74 22                	je     0x6778ee
  6778cc:	8b 40 2c             	mov    eax,DWORD PTR [eax+0x2c]
  6778cf:	50                   	push   eax
  6778d0:	e8 bb c3 0a 00       	call   0x723c90
  6778d5:	83 c4 04             	add    esp,0x4
  6778d8:	85 c0                	test   eax,eax
  6778da:	74 0b                	je     0x6778e7
  6778dc:	80 48 04 10          	or     BYTE PTR [eax+0x4],0x10
  6778e0:	8b c8                	mov    ecx,eax
  6778e2:	e8 39 10 0b 00       	call   0x728920
  6778e7:	c6 86 b8 00 00 00 00 	mov    BYTE PTR [esi+0xb8],0x0
  6778ee:	5e                   	pop    esi
  6778ef:	c3                   	ret
  6778f0:	83 ec 40             	sub    esp,0x40
  6778f3:	53                   	push   ebx
  6778f4:	56                   	push   esi
  6778f5:	8b f1                	mov    esi,ecx
  6778f7:	8b 46 34             	mov    eax,DWORD PTR [esi+0x34]
  6778fa:	57                   	push   edi
  6778fb:	8d 7e 34             	lea    edi,[esi+0x34]
  6778fe:	8b cf                	mov    ecx,edi
  677900:	ff 50 64             	call   DWORD PTR [eax+0x64]
  677903:	8b 17                	mov    edx,DWORD PTR [edi]
  677905:	8b cf                	mov    ecx,edi
  677907:	ff 52 7c             	call   DWORD PTR [edx+0x7c]
  67790a:	8b ce                	mov    ecx,esi
  67790c:	e8 0f 73 07 00       	call   0x6eec20
  677911:	8b ce                	mov    ecx,esi
  677913:	e8 68 26 07 00       	call   0x6e9f80
  677918:	8b ce                	mov    ecx,esi
  67791a:	e8 41 26 07 00       	call   0x6e9f60
  67791f:	8b 86 f0 00 00 00    	mov    eax,DWORD PTR [esi+0xf0]
  677925:	85 c0                	test   eax,eax
  677927:	74 2b                	je     0x677954
  677929:	80 be ec 00 00 00 01 	cmp    BYTE PTR [esi+0xec],0x1
  677930:	74 22                	je     0x677954
  677932:	8b 40 2c             	mov    eax,DWORD PTR [eax+0x2c]
  677935:	50                   	push   eax
  677936:	e8 55 c3 0a 00       	call   0x723c90
  67793b:	83 c4 04             	add    esp,0x4
  67793e:	85 c0                	test   eax,eax
  677940:	74 0b                	je     0x67794d
  677942:	80 60 04 ef          	and    BYTE PTR [eax+0x4],0xef
  677946:	8b c8                	mov    ecx,eax
  677948:	e8 d3 0f 0b 00       	call   0x728920
  67794d:	c6 86 ec 00 00 00 01 	mov    BYTE PTR [esi+0xec],0x1
  677954:	8b 17                	mov    edx,DWORD PTR [edi]
  677956:	6a 00                	push   0x0
  677958:	6a 00                	push   0x0
  67795a:	8b cf                	mov    ecx,edi
  67795c:	ff 52 10             	call   DWORD PTR [edx+0x10]
  67795f:	8b 86 e4 00 00 00    	mov    eax,DWORD PTR [esi+0xe4]
  677965:	8d 8e e4 00 00 00    	lea    ecx,[esi+0xe4]
  67796b:	8d 54 24 0c          	lea    edx,[esp+0xc]
  67796f:	52                   	push   edx
  677970:	ff 50 04             	call   DWORD PTR [eax+0x4]
  677973:	84 c0                	test   al,al
  677975:	74 10                	je     0x677987
  677977:	6a 01                	push   0x1
  677979:	8d 44 24 10          	lea    eax,[esp+0x10]
  67797d:	50                   	push   eax
  67797e:	8b ce                	mov    ecx,esi
  677980:	e8 bb ae ff ff       	call   0x672840
  677985:	eb 2a                	jmp    0x6779b1
  677987:	8b be d0 00 00 00    	mov    edi,DWORD PTR [esi+0xd0]
  67798d:	85 ff                	test   edi,edi
  67798f:	74 20                	je     0x6779b1
  677991:	8b cf                	mov    ecx,edi
  677993:	e8 a8 81 ff ff       	call   0x66fb40
  677998:	6a 00                	push   0x0
  67799a:	6a 08                	push   0x8
  67799c:	57                   	push   edi
  67799d:	b9 30 5b 92 00       	mov    ecx,0x925b30
  6779a2:	e8 c9 89 f5 ff       	call   0x5d0370
  6779a7:	c7 86 d0 00 00 00 00 	mov    DWORD PTR [esi+0xd0],0x0
  6779ae:	00 00 00 
  6779b1:	6a 00                	push   0x0
  6779b3:	8d be a4 00 00 00    	lea    edi,[esi+0xa4]
  6779b9:	68 8b 78 39 57       	push   0x5739788b
  6779be:	8b cf                	mov    ecx,edi
  6779c0:	e8 4b ce dd ff       	call   0x454810
  6779c5:	85 c0                	test   eax,eax
  6779c7:	75 0a                	jne    0x6779d3
  6779c9:	6a 01                	push   0x1
  6779cb:	e8 e0 ef fa ff       	call   0x6269b0
  6779d0:	83 c4 04             	add    esp,0x4
  6779d3:	8a 18                	mov    bl,BYTE PTR [eax]
  6779d5:	6a 00                	push   0x0
  6779d7:	68 bf 8c c5 73       	push   0x73c58cbf
  6779dc:	8b cf                	mov    ecx,edi
  6779de:	e8 2d ce dd ff       	call   0x454810
  6779e3:	85 c0                	test   eax,eax
  6779e5:	75 0a                	jne    0x6779f1
  6779e7:	6a 01                	push   0x1
  6779e9:	e8 c2 ef fa ff       	call   0x6269b0
  6779ee:	83 c4 04             	add    esp,0x4
  6779f1:	80 38 00             	cmp    BYTE PTR [eax],0x0
  6779f4:	74 15                	je     0x677a0b
  6779f6:	8b 86 d0 00 00 00    	mov    eax,DWORD PTR [esi+0xd0]
  6779fc:	85 c0                	test   eax,eax
  6779fe:	74 0f                	je     0x677a0f
