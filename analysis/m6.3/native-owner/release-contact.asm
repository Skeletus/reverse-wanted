
D:/NFS MW/Need for Speed Most Wanted 2005/speed.exe:     file format pei-i386


Disassembly of section .text:

006982a0 <.text+0x2972a0>:
  6982a0:	55                   	push   ebp
  6982a1:	56                   	push   esi
  6982a2:	57                   	push   edi
  6982a3:	8b f9                	mov    edi,ecx
  6982a5:	8b 4c 24 10          	mov    ecx,DWORD PTR [esp+0x10]
  6982a9:	8b 47 78             	mov    eax,DWORD PTR [edi+0x78]
  6982ac:	8b 51 60             	mov    edx,DWORD PTR [ecx+0x60]
  6982af:	8b 28                	mov    ebp,DWORD PTR [eax]
  6982b1:	83 c1 60             	add    ecx,0x60
  6982b4:	ff 52 34             	call   DWORD PTR [edx+0x34]
  6982b7:	84 c0                	test   al,al
  6982b9:	8b 74 24 18          	mov    esi,DWORD PTR [esp+0x18]
  6982bd:	75 39                	jne    0x6982f8
  6982bf:	8b 87 84 00 00 00    	mov    eax,DWORD PTR [edi+0x84]
  6982c5:	8a 88 fd 00 00 00    	mov    cl,BYTE PTR [eax+0xfd]
  6982cb:	84 c9                	test   cl,cl
  6982cd:	74 0c                	je     0x6982db
  6982cf:	c7 86 cc 00 00 00 00 	mov    DWORD PTR [esi+0xcc],0x0
  6982d6:	00 00 00 
  6982d9:	eb 16                	jmp    0x6982f1
  6982db:	8a 4d 1c             	mov    cl,BYTE PTR [ebp+0x1c]
  6982de:	d0 e9                	shr    cl,1
  6982e0:	f6 c1 01             	test   cl,0x1
  6982e3:	74 13                	je     0x6982f8
  6982e5:	d9 87 0c 01 00 00    	fld    DWORD PTR [edi+0x10c]
  6982eb:	d9 9e cc 00 00 00    	fstp   DWORD PTR [esi+0xcc]
  6982f1:	c6 86 c8 00 00 00 01 	mov    BYTE PTR [esi+0xc8],0x1
  6982f8:	8b 87 84 00 00 00    	mov    eax,DWORD PTR [edi+0x84]
  6982fe:	8b 50 30             	mov    edx,DWORD PTR [eax+0x30]
  698301:	83 c0 30             	add    eax,0x30
  698304:	89 96 bc 00 00 00    	mov    DWORD PTR [esi+0xbc],edx
  69830a:	8b 48 04             	mov    ecx,DWORD PTR [eax+0x4]
  69830d:	89 8e c0 00 00 00    	mov    DWORD PTR [esi+0xc0],ecx
  698313:	8b 50 08             	mov    edx,DWORD PTR [eax+0x8]
  698316:	89 96 c4 00 00 00    	mov    DWORD PTR [esi+0xc4],edx
  69831c:	8b bf 84 00 00 00    	mov    edi,DWORD PTR [edi+0x84]
  698322:	d9 47 3c             	fld    DWORD PTR [edi+0x3c]
  698325:	d8 1d 68 09 89 00    	fcomp  DWORD PTR ds:0x890968
  69832b:	df e0                	fnstsw ax
  69832d:	f6 c4 41             	test   ah,0x41
  698330:	75 14                	jne    0x698346
  698332:	d9 86 d0 00 00 00    	fld    DWORD PTR [esi+0xd0]
  698338:	51                   	push   ecx
  698339:	d8 4f 3c             	fmul   DWORD PTR [edi+0x3c]
  69833c:	8b ce                	mov    ecx,esi
  69833e:	d9 1c 24             	fstp   DWORD PTR [esp]
  698341:	e8 ca ef de ff       	call   0x487310
  698346:	8a 45 1c             	mov    al,BYTE PTR [ebp+0x1c]
  698349:	c0 e8 07             	shr    al,0x7
  69834c:	a8 01                	test   al,0x1
  69834e:	74 07                	je     0x698357
  698350:	c6 86 10 01 00 00 01 	mov    BYTE PTR [esi+0x110],0x1
  698357:	5f                   	pop    edi
  698358:	5e                   	pop    esi
  698359:	5d                   	pop    ebp
  69835a:	c2 0c 00             	ret    0xc
  69835d:	cc                   	int3
  69835e:	cc                   	int3
  69835f:	cc                   	int3
