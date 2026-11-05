
D:/NFS MW/Need for Speed Most Wanted 2005/speed.exe:     file format pei-i386


Disassembly of section .text:

006828d0 <.text+0x2818d0>:
  6828d0:	83 ec 08             	sub    esp,0x8
  6828d3:	55                   	push   ebp
  6828d4:	8b e9                	mov    ebp,ecx
  6828d6:	0f bf 45 08          	movsx  eax,WORD PTR [ebp+0x8]
  6828da:	56                   	push   esi
  6828db:	57                   	push   edi
  6828dc:	50                   	push   eax
  6828dd:	b9 c0 61 92 00       	mov    ecx,0x9261c0
  6828e2:	89 6c 24 14          	mov    DWORD PTR [esp+0x14],ebp
  6828e6:	e8 d5 f8 fe ff       	call   0x6721c0
  6828eb:	8b f8                	mov    edi,eax
  6828ed:	a1 00 e0 91 00       	mov    eax,ds:0x91e000
  6828f2:	85 c0                	test   eax,eax
  6828f4:	74 0a                	je     0x682900
  6828f6:	8a 88 8a 19 00 00    	mov    cl,BYTE PTR [eax+0x198a]
  6828fc:	84 c9                	test   cl,cl
  6828fe:	75 30                	jne    0x682930
  682900:	85 ff                	test   edi,edi
  682902:	74 4a                	je     0x68294e
  682904:	d9 07                	fld    DWORD PTR [edi]
  682906:	d8 05 30 93 8a 00    	fadd   DWORD PTR ds:0x8a9330
  68290c:	d9 5c 24 0c          	fstp   DWORD PTR [esp+0xc]
  682910:	e8 cb 64 06 00       	call   0x6e8de0
  682915:	d8 5c 24 0c          	fcomp  DWORD PTR [esp+0xc]
  682919:	df e0                	fnstsw ax
  68291b:	f6 c4 41             	test   ah,0x41
  68291e:	75 10                	jne    0x682930
  682920:	83 c7 08             	add    edi,0x8
  682923:	33 c0                	xor    eax,eax
  682925:	b9 40 00 00 00       	mov    ecx,0x40
  68292a:	f3 ab                	rep stos DWORD PTR es:[edi],eax
  68292c:	33 ff                	xor    edi,edi
  68292e:	eb 1e                	jmp    0x68294e
  682930:	85 ff                	test   edi,edi
  682932:	74 1a                	je     0x68294e
  682934:	33 c0                	xor    eax,eax
  682936:	8d 4f 08             	lea    ecx,[edi+0x8]
  682939:	8d a4 24 00 00 00 00 	lea    esp,[esp+0x0]
  682940:	83 39 00             	cmp    DWORD PTR [ecx],0x0
  682943:	75 19                	jne    0x68295e
  682945:	40                   	inc    eax
  682946:	83 c1 04             	add    ecx,0x4
  682949:	83 f8 40             	cmp    eax,0x40
  68294c:	7c f2                	jl     0x682940
  68294e:	0f bf 4d 08          	movsx  ecx,WORD PTR [ebp+0x8]
  682952:	51                   	push   ecx
  682953:	8b 0d 0c e0 91 00    	mov    ecx,DWORD PTR ds:0x91e00c
  682959:	e8 92 1f f6 ff       	call   0x5e48f0
  68295e:	33 f6                	xor    esi,esi
  682960:	66 39 75 0c          	cmp    WORD PTR [ebp+0xc],si
  682964:	7e 52                	jle    0x6829b8
  682966:	53                   	push   ebx
  682967:	8b 5c 24 1c          	mov    ebx,DWORD PTR [esp+0x1c]
  68296b:	83 c5 10             	add    ebp,0x10
  68296e:	8b ff                	mov    edi,edi
  682970:	85 ff                	test   edi,edi
  682972:	c6 44 24 1c 00       	mov    BYTE PTR [esp+0x1c],0x0
  682977:	74 21                	je     0x68299a
  682979:	81 fe 00 08 00 00    	cmp    esi,0x800
  68297f:	73 19                	jae    0x68299a
  682981:	8b d6                	mov    edx,esi
  682983:	c1 ea 05             	shr    edx,0x5
  682986:	8b 44 97 08          	mov    eax,DWORD PTR [edi+edx*4+0x8]
  68298a:	8b ce                	mov    ecx,esi
  68298c:	83 e1 1f             	and    ecx,0x1f
  68298f:	d3 e8                	shr    eax,cl
  682991:	a8 01                	test   al,0x1
  682993:	74 05                	je     0x68299a
  682995:	c6 44 24 1c 01       	mov    BYTE PTR [esp+0x1c],0x1
  68299a:	8b 4c 24 1c          	mov    ecx,DWORD PTR [esp+0x1c]
  68299e:	51                   	push   ecx
  68299f:	53                   	push   ebx
  6829a0:	8b cd                	mov    ecx,ebp
  6829a2:	e8 79 ec ff ff       	call   0x681620
  6829a7:	8b 54 24 14          	mov    edx,DWORD PTR [esp+0x14]
  6829ab:	0f bf 42 0c          	movsx  eax,WORD PTR [edx+0xc]
  6829af:	46                   	inc    esi
  6829b0:	83 c5 40             	add    ebp,0x40
  6829b3:	3b f0                	cmp    esi,eax
  6829b5:	7c b9                	jl     0x682970
  6829b7:	5b                   	pop    ebx
  6829b8:	5f                   	pop    edi
  6829b9:	5e                   	pop    esi
  6829ba:	5d                   	pop    ebp
  6829bb:	83 c4 08             	add    esp,0x8
  6829be:	c2 04 00             	ret    0x4
  6829c1:	cc                   	int3
  6829c2:	cc                   	int3
  6829c3:	cc                   	int3
  6829c4:	cc                   	int3
  6829c5:	cc                   	int3
  6829c6:	cc                   	int3
  6829c7:	cc                   	int3
  6829c8:	cc                   	int3
  6829c9:	cc                   	int3
  6829ca:	cc                   	int3
  6829cb:	cc                   	int3
  6829cc:	cc                   	int3
  6829cd:	cc                   	int3
  6829ce:	cc                   	int3
  6829cf:	cc                   	int3
