
D:/NFS MW/Need for Speed Most Wanted 2005/speed.exe:     file format pei-i386


Disassembly of section .text:

00693710 <.text+0x292710>:
  693710:	ff 57 8b             	call   DWORD PTR [edi-0x75]
  693713:	7c 24                	jl     0x693739
  693715:	0c b9                	or     al,0xb9
  693717:	10 00                	adc    BYTE PTR [eax],al
  693719:	00 00                	add    BYTE PTR [eax],al
  69371b:	be 28 30 8a 00       	mov    esi,0x8a3028
  693720:	f3 a5                	rep movs DWORD PTR es:[edi],DWORD PTR ds:[esi]
  693722:	5f                   	pop    edi
  693723:	5e                   	pop    esi
  693724:	c2 04 00             	ret    0x4
  693727:	cc                   	int3
  693728:	cc                   	int3
  693729:	cc                   	int3
  69372a:	cc                   	int3
  69372b:	cc                   	int3
  69372c:	cc                   	int3
  69372d:	cc                   	int3
  69372e:	cc                   	int3
  69372f:	cc                   	int3
  693730:	51                   	push   ecx
  693731:	56                   	push   esi
  693732:	8b f1                	mov    esi,ecx
  693734:	8a 86 84 00 00 00    	mov    al,BYTE PTR [esi+0x84]
  69373a:	84 c0                	test   al,al
  69373c:	74 6f                	je     0x6937ad
  69373e:	6a 00                	push   0x0
  693740:	68 f8 f7 41 c1       	push   0xc141f7f8
  693745:	8d 4e 70             	lea    ecx,[esi+0x70]
  693748:	e8 c3 10 dc ff       	call   0x454810
  69374d:	85 c0                	test   eax,eax
  69374f:	75 0a                	jne    0x69375b
  693751:	6a 04                	push   0x4
  693753:	e8 58 32 f9 ff       	call   0x6269b0
  693758:	83 c4 04             	add    esp,0x4
  69375b:	d9 00                	fld    DWORD PTR [eax]
  69375d:	d9 54 24 04          	fst    DWORD PTR [esp+0x4]
  693761:	d8 1d 68 09 89 00    	fcomp  DWORD PTR ds:0x890968
  693767:	df e0                	fnstsw ax
  693769:	f6 c4 41             	test   ah,0x41
  69376c:	75 3f                	jne    0x6937ad
  69376e:	8b 06                	mov    eax,DWORD PTR [esi]
  693770:	8b ce                	mov    ecx,esi
  693772:	ff 50 2c             	call   DWORD PTR [eax+0x2c]
  693775:	84 c0                	test   al,al
  693777:	75 12                	jne    0x69378b
  693779:	d9 44 24 0c          	fld    DWORD PTR [esp+0xc]
  69377d:	d8 86 88 00 00 00    	fadd   DWORD PTR [esi+0x88]
  693783:	d9 9e 88 00 00 00    	fstp   DWORD PTR [esi+0x88]
  693789:	eb 0a                	jmp    0x693795
  69378b:	c7 86 88 00 00 00 00 	mov    DWORD PTR [esi+0x88],0x0
  693792:	00 00 00 
  693795:	d9 86 88 00 00 00    	fld    DWORD PTR [esi+0x88]
  69379b:	d8 5c 24 04          	fcomp  DWORD PTR [esp+0x4]
  69379f:	df e0                	fnstsw ax
  6937a1:	f6 c4 41             	test   ah,0x41
  6937a4:	75 07                	jne    0x6937ad
  6937a6:	8b 16                	mov    edx,DWORD PTR [esi]
  6937a8:	8b ce                	mov    ecx,esi
  6937aa:	ff 52 60             	call   DWORD PTR [edx+0x60]
  6937ad:	5e                   	pop    esi
  6937ae:	59                   	pop    ecx
  6937af:	c2 04 00             	ret    0x4
  6937b2:	cc                   	int3
  6937b3:	cc                   	int3
  6937b4:	cc                   	int3
  6937b5:	cc                   	int3
  6937b6:	cc                   	int3
  6937b7:	cc                   	int3
  6937b8:	cc                   	int3
  6937b9:	cc                   	int3
  6937ba:	cc                   	int3
  6937bb:	cc                   	int3
  6937bc:	cc                   	int3
  6937bd:	cc                   	int3
  6937be:	cc                   	int3
  6937bf:	cc                   	int3
  6937c0:	6a ff                	push   0xffffffff
  6937c2:	64 a1 00 00 00 00    	mov    eax,fs:0x0
  6937c8:	68 58 bf 87 00       	push   0x87bf58
  6937cd:	50                   	push   eax
  6937ce:	64 89 25 00 00 00 00 	mov    DWORD PTR fs:0x0,esp
  6937d5:	83 ec 1c             	sub    esp,0x1c
  6937d8:	53                   	push   ebx
  6937d9:	55                   	push   ebp
  6937da:	56                   	push   esi
  6937db:	57                   	push   edi
  6937dc:	8b f9                	mov    edi,ecx
  6937de:	8b 8f a0 00 00 00    	mov    ecx,DWORD PTR [edi+0xa0]
  6937e4:	85 c9                	test   ecx,ecx
  6937e6:	74 05                	je     0x6937ed
  6937e8:	e8 c3 47 fd ff       	call   0x667fb0
  6937ed:	8b 47 34             	mov    eax,DWORD PTR [edi+0x34]
  6937f0:	8d 77 34             	lea    esi,[edi+0x34]
  6937f3:	8b ce                	mov    ecx,esi
  6937f5:	ff 50 40             	call   DWORD PTR [eax+0x40]
  6937f8:	8b 68 28             	mov    ebp,DWORD PTR [eax+0x28]
  6937fb:	8b 16                	mov    edx,DWORD PTR [esi]
  6937fd:	83 c0 28             	add    eax,0x28
  693800:	8d 44 24 10          	lea    eax,[esp+0x10]
  693804:	50                   	push   eax
  693805:	8b ce                	mov    ecx,esi
  693807:	ff 52 08             	call   DWORD PTR [edx+0x8]
  69380a:	8b 16                	mov    edx,DWORD PTR [esi]
  69380c:	8b 9f c0 00 00 00    	mov    ebx,DWORD PTR [edi+0xc0]
  693812:	8b ce                	mov    ecx,esi
  693814:	ff 52 0c             	call   DWORD PTR [edx+0xc]
  693817:	89 44 24 20          	mov    DWORD PTR [esp+0x20],eax
  69381b:	8b 44 24 10          	mov    eax,DWORD PTR [esp+0x10]
  69381f:	c7 44 24 18 80 b1 8a 	mov    DWORD PTR [esp+0x18],0x8ab180
  693826:	00 
  693827:	89 5c 24 1c          	mov    DWORD PTR [esp+0x1c],ebx
  69382b:	89 44 24 24          	mov    DWORD PTR [esp+0x24],eax
  69382f:	89 6c 24 28          	mov    DWORD PTR [esp+0x28],ebp
  693833:	8d 4c 24 18          	lea    ecx,[esp+0x18]
  693837:	51                   	push   ecx
  693838:	51                   	push   ecx
  693839:	8b c4                	mov    eax,esp
  69383b:	33 f6                	xor    esi,esi
  69383d:	8b cf                	mov    ecx,edi
  69383f:	89 74 24 3c          	mov    DWORD PTR [esp+0x3c],esi
  693843:	89 64 24 1c          	mov    DWORD PTR [esp+0x1c],esp
  693847:	c7 00 6e 14 4c 80    	mov    DWORD PTR [eax],0x804c146e
  69384d:	e8 ce 0d 06 00       	call   0x6f4620
  693852:	8a 87 b8 00 00 00    	mov    al,BYTE PTR [edi+0xb8]
  693858:	84 c0                	test   al,al
  69385a:	75 3b                	jne    0x693897
  69385c:	56                   	push   esi
  69385d:	68 f8 f7 41 c1       	push   0xc141f7f8
  693862:	8d 8f a4 00 00 00    	lea    ecx,[edi+0xa4]
  693868:	e8 a3 0f dc ff       	call   0x454810
  69386d:	3b c6                	cmp    eax,esi
  69386f:	75 0a                	jne    0x69387b
  693871:	6a 04                	push   0x4
  693873:	e8 38 31 f9 ff       	call   0x6269b0
  693878:	83 c4 04             	add    esp,0x4
  69387b:	d9 00                	fld    DWORD PTR [eax]
  69387d:	d8 1d 68 09 89 00    	fcomp  DWORD PTR ds:0x890968
  693883:	df e0                	fnstsw ax
  693885:	f6 c4 41             	test   ah,0x41
  693888:	75 0d                	jne    0x693897
  69388a:	c6 87 b8 00 00 00 01 	mov    BYTE PTR [edi+0xb8],0x1
  693891:	89 b7 bc 00 00 00    	mov    DWORD PTR [edi+0xbc],esi
  693897:	8b 97 ac 00 00 00    	mov    edx,DWORD PTR [edi+0xac]
  69389d:	51                   	push   ecx
  69389e:	8b 4a              	mov    ecx,DWORD PTR [edx+0x8]
