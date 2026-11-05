
D:/NFS MW/Need for Speed Most Wanted 2005/speed.exe:     file format pei-i386


Disassembly of section .text:

004fe5e0 <.text+0xfd5e0>:
  4fe5e0:	55                   	push   ebp
  4fe5e1:	8b ec                	mov    ebp,esp
  4fe5e3:	83 e4 f0             	and    esp,0xfffffff0
  4fe5e6:	81 ec b4 00 00 00    	sub    esp,0xb4
  4fe5ec:	53                   	push   ebx
  4fe5ed:	56                   	push   esi
  4fe5ee:	8b f1                	mov    esi,ecx
  4fe5f0:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  4fe5f3:	85 c0                	test   eax,eax
  4fe5f5:	57                   	push   edi
  4fe5f6:	0f 84 85 01 00 00    	je     0x4fe781
  4fe5fc:	8b 46 08             	mov    eax,DWORD PTR [esi+0x8]
  4fe5ff:	8b 88 b4 00 00 00    	mov    ecx,DWORD PTR [eax+0xb4]
  4fe605:	8b b8 e4 00 00 00    	mov    edi,DWORD PTR [eax+0xe4]
  4fe60b:	8b 98 b0 00 00 00    	mov    ebx,DWORD PTR [eax+0xb0]
  4fe611:	8b 80 ac 00 00 00    	mov    eax,DWORD PTR [eax+0xac]
  4fe617:	8d 94 24 80 00 00 00 	lea    edx,[esp+0x80]
  4fe61e:	52                   	push   edx
  4fe61f:	50                   	push   eax
  4fe620:	89 4c 24 20          	mov    DWORD PTR [esp+0x20],ecx
  4fe624:	e8 17 ff ff ff       	call   0x4fe540
  4fe629:	8d 8c 24 98 00 00 00 	lea    ecx,[esp+0x98]
  4fe630:	51                   	push   ecx
  4fe631:	57                   	push   edi
  4fe632:	e8 09 ff ff ff       	call   0x4fe540
  4fe637:	8d 94 24 b0 00 00 00 	lea    edx,[esp+0xb0]
  4fe63e:	52                   	push   edx
  4fe63f:	53                   	push   ebx
  4fe640:	e8 fb fe ff ff       	call   0x4fe540
  4fe645:	8b 4c 24 30          	mov    ecx,DWORD PTR [esp+0x30]
  4fe649:	8d 84 24 c8 00 00 00 	lea    eax,[esp+0xc8]
  4fe650:	50                   	push   eax
  4fe651:	51                   	push   ecx
  4fe652:	e8 e9 fe ff ff       	call   0x4fe540
  4fe657:	33 c0                	xor    eax,eax
  4fe659:	b9 10 00 00 00       	mov    ecx,0x10
  4fe65e:	8d 7c 24 60          	lea    edi,[esp+0x60]
  4fe662:	f3 ab                	rep stos DWORD PTR es:[edi],eax
  4fe664:	8b 46 08             	mov    eax,DWORD PTR [esi+0x8]
  4fe667:	8b 50 44             	mov    edx,DWORD PTR [eax+0x44]
  4fe66a:	8b 48 48             	mov    ecx,DWORD PTR [eax+0x48]
  4fe66d:	d9 40 50             	fld    DWORD PTR [eax+0x50]
  4fe670:	89 54 24 44          	mov    DWORD PTR [esp+0x44],edx
  4fe674:	d8 0d 30 4c 89 00    	fmul   DWORD PTR ds:0x894c30
  4fe67a:	8b 50 4c             	mov    edx,DWORD PTR [eax+0x4c]
  4fe67d:	89 4c 24 48          	mov    DWORD PTR [esp+0x48],ecx
  4fe681:	89 54 24 4c          	mov    DWORD PTR [esp+0x4c],edx
  4fe685:	d9 5c 24 38          	fstp   DWORD PTR [esp+0x38]
  4fe689:	d9 40 54             	fld    DWORD PTR [eax+0x54]
  4fe68c:	d8 0d 30 4c 89 00    	fmul   DWORD PTR ds:0x894c30
  4fe692:	d9 5c 24 3c          	fstp   DWORD PTR [esp+0x3c]
  4fe696:	d9 40 58             	fld    DWORD PTR [eax+0x58]
  4fe699:	8b 54 24 3c          	mov    edx,DWORD PTR [esp+0x3c]
  4fe69d:	d8 0d 30 4c 89 00    	fmul   DWORD PTR ds:0x894c30
  4fe6a3:	d9 5c 24 58          	fstp   DWORD PTR [esp+0x58]
  4fe6a7:	d9 40 5c             	fld    DWORD PTR [eax+0x5c]
  4fe6aa:	8b 5c 24 58          	mov    ebx,DWORD PTR [esp+0x58]
  4fe6ae:	d8 0d 30 4c 89 00    	fmul   DWORD PTR ds:0x894c30
  4fe6b4:	d9 5c 24 5c          	fstp   DWORD PTR [esp+0x5c]
  4fe6b8:	d9 40 40             	fld    DWORD PTR [eax+0x40]
  4fe6bb:	8b 7c 24 5c          	mov    edi,DWORD PTR [esp+0x5c]
  4fe6bf:	d8 0d d4 33 89 00    	fmul   DWORD PTR ds:0x8933d4
  4fe6c5:	57                   	push   edi
  4fe6c6:	d9 44 24 48          	fld    DWORD PTR [esp+0x48]
  4fe6ca:	53                   	push   ebx
  4fe6cb:	d8 0d d4 33 89 00    	fmul   DWORD PTR ds:0x8933d4
  4fe6d1:	d9 44 24 50          	fld    DWORD PTR [esp+0x50]
  4fe6d5:	d8 0d d4 33 89 00    	fmul   DWORD PTR ds:0x8933d4
  4fe6db:	d9 5c 24 50          	fstp   DWORD PTR [esp+0x50]
  4fe6df:	8b 44 24 50          	mov    eax,DWORD PTR [esp+0x50]
  4fe6e3:	d9 44 24 54          	fld    DWORD PTR [esp+0x54]
  4fe6e7:	89 84 24 88 00 00 00 	mov    DWORD PTR [esp+0x88],eax
  4fe6ee:	d8 0d d4 33 89 00    	fmul   DWORD PTR ds:0x8933d4
  4fe6f4:	8b 46 08             	mov    eax,DWORD PTR [esi+0x8]
  4fe6f7:	d9 5c 24 54          	fstp   DWORD PTR [esp+0x54]
  4fe6fb:	8b 4c 24 54          	mov    ecx,DWORD PTR [esp+0x54]
  4fe6ff:	d9 c9                	fxch   st(1)
  4fe701:	89 8c 24 98 00 00 00 	mov    DWORD PTR [esp+0x98],ecx
  4fe708:	d9 5c 24 68          	fstp   DWORD PTR [esp+0x68]
  4fe70c:	d9 5c 24 78          	fstp   DWORD PTR [esp+0x78]
  4fe710:	d9 40 20             	fld    DWORD PTR [eax+0x20]
  4fe713:	d8 0d d4 9d 89 00    	fmul   DWORD PTR ds:0x899dd4
  4fe719:	d9 5c 24 6c          	fstp   DWORD PTR [esp+0x6c]
  4fe71d:	d9 40 24             	fld    DWORD PTR [eax+0x24]
  4fe720:	d8 0d d4 9d 89 00    	fmul   DWORD PTR ds:0x899dd4
  4fe726:	d9 5c 24 7c          	fstp   DWORD PTR [esp+0x7c]
  4fe72a:	d9 40 28             	fld    DWORD PTR [eax+0x28]
  4fe72d:	d8 0d d4 9d 89 00    	fmul   DWORD PTR ds:0x899dd4
  4fe733:	d9 9c 24 8c 00 00 00 	fstp   DWORD PTR [esp+0x8c]
  4fe73a:	d9 40 2c             	fld    DWORD PTR [eax+0x2c]
  4fe73d:	d8 0d d4 9d 89 00    	fmul   DWORD PTR ds:0x899dd4
  4fe743:	d9 9c 24 9c 00 00 00 	fstp   DWORD PTR [esp+0x9c]
  4fe74a:	8b 44 24 40          	mov    eax,DWORD PTR [esp+0x40]
  4fe74e:	52                   	push   edx
  4fe74f:	50                   	push   eax
  4fe750:	8d 8c 24 b0 00 00 00 	lea    ecx,[esp+0xb0]
  4fe757:	51                   	push   ecx
  4fe758:	8d 56 20             	lea    edx,[esi+0x20]
  4fe75b:	52                   	push   edx
  4fe75c:	e8 0f 03 f6 ff       	call   0x45ea70
  4fe761:	8b 44 24 54          	mov    eax,DWORD PTR [esp+0x54]
  4fe765:	8b 4c 24 50          	mov    ecx,DWORD PTR [esp+0x50]
  4fe769:	57                   	push   edi
  4fe76a:	53                   	push   ebx
  4fe76b:	50                   	push   eax
  4fe76c:	51                   	push   ecx
  4fe76d:	8d 94 24 88 00 00 00 	lea    edx,[esp+0x88]
  4fe774:	52                   	push   edx
  4fe775:	83 c6 60             	add    esi,0x60
  4fe778:	56                   	push   esi
  4fe779:	e8 f2 02 f6 ff       	call   0x45ea70
  4fe77e:	83 c4 50             	add    esp,0x50
  4fe781:	5f                   	pop    edi
  4fe782:	5e                   	pop    esi
  4fe783:	5b                   	pop    ebx
  4fe784:	8b e5                	mov    esp,ebp
  4fe786:	5d                   	pop    ebp
  4fe787:	c3                   	ret
  4fe788:	cc                   	int3
  4fe789:	cc                   	int3
  4fe78a:	cc                   	int3
  4fe78b:	cc                   	int3
  4fe78c:	cc                   	int3
  4fe78d:	cc                   	int3
  4fe78e:	cc                   	int3
  4fe78f:	cc                   	int3
  4fe790:	56                   	push   esi
  4fe791:	8b f1                	mov    esi,ecx
  4fe793:	e8 08 42 f0 ff       	call   0x4029a0
  4fe798:	8b c6                	mov    eax,esi
  4fe79a:	5e                   	pop    esi
  4fe79b:	c3                   	ret
  4fe79c:	cc                   	int3
  4fe79d:	cc                   	int3
  4fe79e:	cc                   	int3
  4fe79f:	cc                   	int3
  4fe7a0:	55                   	push   ebp
  4fe7a1:	8b ec                	mov    ebp,esp
  4fe7a3:	83 e4 f0             	and    esp,0xfffffff0
  4fe7a6:	83 ec 24             	sub    esp,0x24
  4fe7a9:	8b 45 08             	mov    eax,DWORD PTR [ebp+0x8]
  4fe7ac:	53                   	push   ebx
  4fe7ad:	56                   	push   esi
  4fe7ae:	57                   	push   edi
  4fe7af:	6a 00                	push   0x0
  4fe7b1:	50                   	push   eax
  4fe7b2:	8d 4c 24 28          	lea    ecx,[esp+0x28]
  4fe7b6:	51                   	push   ecx
  4fe7b7:	e8 e4 04 f6 ff       	call   0x45eca0
  4fe7bc:	d9 44 24 2c          	fld    DWORD PTR [esp+0x2c]
  4fe7c0:	8b 75 10             	mov    esi,DWORD PTR [ebp+0x10]
  4fe7c3:	66 8b 5e 6a          	mov    bx,WORD PTR [esi+0x6a]
  4fe7c7:	d9 5e 0c             	fstp   DWORD PTR [esi+0xc]
  4fe7ca:	d9 44 24 30          	fld    DWORD PTR [esp+0x30]
  4fe7ce:	83 c4 0c             	add    esp,0xc
  4fe7d1:	e8 aa 63 2c 00       	call   0x7c4b80
  4fe7d6:	f6 c3 01             	test   bl,0x1
  4fe7d9:	75 04                	jne    0x4fe7df
  4fe7db:	03 d8                	add    ebx,eax
  4fe7dd:	eb 02                	jmp    0x4fe7e1
  4fe7df:	2b d8                	sub    ebx,eax
  4fe7e1:	8b 55 0c             	mov    edx,DWORD PTR [ebp+0xc]
  4fe7e4:	6a 00                	push   0x0
  4fe7e6:	52                   	push   edx
  4fe7e7:	8d 44 24 18          	lea    eax,[esp+0x18]
  4fe7eb:	50                   	push   eax
  4fe7ec:	66 89 5e 6a          	mov    WORD PTR [esi+0x6a],bx
  4fe7f0:	e8 ab 04 f6 ff       	call   0x45eca0
  4fe7f5:	d9 44 24 1c          	fld    DWORD PTR [esp+0x1c]
  4fe7f9:	d8 0d d8 9d 89 00    	fmul   DWORD PTR ds:0x899dd8
  4fe7ff:	83 c4 0c             	add    esp,0xc
  4fe802:	d9 5c 24 10          	fstp   DWORD PTR [esp+0x10]
  4fe806:	d9 44 24 14          	fld    DWORD PTR [esp+0x14]
  4fe80a:	d8 0d d8 9d 89 00    	fmul   DWORD PTR ds:0x899dd8
  4fe810:	d9 5c 24 14          	fstp   DWORD PTR [esp+0x14]
  4fe814:	d9 44 24 18          	fld    DWORD PTR [esp+0x18]
  4fe818:	d8 0d d8 9d 89 00    	fmul   DWORD PTR ds:0x899dd8
  4fe81e:	d9 5c 24 18          	fstp   DWORD PTR [esp+0x18]
  4fe822:	d9 44 24 1c          	fld    DWORD PTR [esp+0x1c]
  4fe826:	d8 0d d8 9d 89 00    	fmul   DWORD PTR ds:0x899dd8
  4fe82c:	d9 44 24 10          	fld    DWORD PTR [esp+0x10]
  4fe830:	d8 1d 68 09 89 00    	fcomp  DWORD PTR ds:0x890968
  4fe836:	df e0                	fnstsw ax
  4fe838:	f6 c4 05             	test   ah,0x5
  4fe83b:	7a 08                	jp     0x4fe845
  4fe83d:	c7 44 24 10 00 00 00 	mov    DWORD PTR [esp+0x10],0x0
  4fe844:	00 
  4fe845:	d9 44 24 14          	fld    DWORD PTR [esp+0x14]
  4fe849:	d8 1d 68 09 89 00    	fcomp  DWORD PTR ds:0x890968
  4fe84f:	df                 	fnstsw ax
