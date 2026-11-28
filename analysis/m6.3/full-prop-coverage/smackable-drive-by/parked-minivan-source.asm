; Installed speed.exe SHA256 80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c
; Selected objdump Intel-syntax instructions from the fragment handler and source interface.
  63b367:	mov    eax,ds:0x930514
  63b36c:	lea    edx,[eax+ecx*8]
  63b36f:	push   edx
  63b370:	push   eax
  63b371:	call   0x5d51f0
  63b376:	add    esp,0xc
  63b379:	cmp    eax,edi
  63b37b:	je     0x63b631
  63b381:	mov    ebx,DWORD PTR [eax+0x4]
  63b384:	cmp    ebx,edi
  63b386:	je     0x63b631
  63b38c:	cmp    DWORD PTR [ebp+0x28],edi
  63b38f:	mov    DWORD PTR [esp+0x14],edi
  63b393:	jne    0x63b3a8
  63b395:	mov    eax,DWORD PTR [ebx]
  63b397:	lea    ecx,[ebp+0x8]
  63b39a:	push   ecx
  63b39b:	mov    ecx,ebx
  63b39d:	call   DWORD PTR [eax+0x70]
  63b3a0:	test   al,al
  63b3a2:	je     0x63b631
  63b3a8:	cmp    DWORD PTR [ebp+0x18],edi
  63b3ab:	jne    0x63b3c8
  63b3ad:	mov    edx,DWORD PTR [ebp+0x8]
  63b3b0:	push   ecx
  63b3b1:	mov    eax,esp
  63b3b3:	mov    DWORD PTR [eax],edx
  63b3b5:	mov    eax,DWORD PTR [ebx]
  63b3b7:	mov    ecx,ebx
  63b3b9:	mov    DWORD PTR [esp+0x14],esp
  63b3bd:	call   DWORD PTR [eax+0x4c]
  63b3c0:	cmp    eax,edi
  63b3c2:	jne    0x63b631
  63b3c8:	push   ecx
  63b3c9:	mov    ecx,DWORD PTR [ebp+0x10]
  63b3cc:	mov    eax,esp
  63b3ce:	mov    DWORD PTR [eax],ecx
  63b3d0:	mov    edx,DWORD PTR [ebp+0xc]
  63b3d3:	mov    DWORD PTR [esp+0x14],esp
  63b3d7:	push   ecx
  63b3d8:	mov    eax,esp
  63b3da:	mov    DWORD PTR [esp+0x18],esp
  63b3de:	push   ecx
  63b3df:	mov    DWORD PTR [eax],edx
  63b3e1:	mov    ecx,DWORD PTR [ebp+0x8]
  63b3e4:	mov    eax,esp
  63b3e6:	mov    DWORD PTR [eax],ecx
  63b3e8:	mov    edx,DWORD PTR [ebx]
  63b3ea:	mov    ecx,ebx
  63b3ec:	mov    DWORD PTR [esp+0x1c],esp
  63b3f0:	call   DWORD PTR [edx+0x5c]
  63b3f3:	mov    esi,eax
  63b3f5:	cmp    esi,edi
  63b3f7:	je     0x63b631
  63b40e:	mov    eax,DWORD PTR [ebx]
  63b410:	lea    ecx,[esp+0x114]
  63b417:	push   ecx
  63b418:	mov    ecx,ebx
  63b41a:	call   DWORD PTR [eax+0x3c]
  63b41d:	lea    edx,[esp+0xd4]
  63b424:	push   edx
  63b425:	mov    ecx,edi
  63b427:	call   0x620b90
  63b42c:	lea    eax,[esp+0x94]
  63b433:	push   eax
  63b434:	lea    ecx,[esp+0x118]
  63b43b:	push   ecx
  63b43c:	lea    edx,[esp+0xdc]
  63b443:	push   edx
  63b444:	call   0x5cab00
  63b50f:	mov    eax,DWORD PTR [ebp+0x24]
  63b512:	test   eax,eax
  63b514:	je     0x63b521
  63b516:	mov    edx,DWORD PTR [ebx]
  63b518:	lea    eax,[ebp+0x8]
  63b51b:	push   eax
  63b51c:	mov    ecx,ebx
  63b51e:	call   DWORD PTR [edx+0x68]
  63b521:	mov    eax,DWORD PTR [ebp+0x20]
  63b524:	test   eax,eax
  63b526:	je     0x63b52f
  63b528:	mov    eax,DWORD PTR [ebx]
  63b52a:	mov    ecx,ebx
  63b52c:	call   DWORD PTR [eax+0x28]
  63b52f:	test   edi,edi
  63b531:	je     0x63b631
  66b4a0:	push   esi
  66b4a1:	mov    esi,ecx
  66b4a3:	mov    al,BYTE PTR [esi+0xb8]
  66b4a9:	test   al,al
  66b4ab:	push   edi
  66b4ac:	je     0x66b4d7
  66b4ae:	mov    edi,DWORD PTR [esp+0xc]
  66b4b2:	mov    eax,DWORD PTR [esi+0xb0]
  66b4b8:	lea    ecx,[esi+0xb0]
  66b4be:	push   edi
  66b4bf:	call   DWORD PTR [eax+0x4]
  66b4c2:	test   al,al
  66b4c4:	jne    0x66b513
  66b4c6:	mov    esi,0x8a3028
  66b4cb:	mov    ecx,0x10
  66b4d0:	rep movs DWORD PTR es:[edi],DWORD PTR ds:[esi]
  66b4d2:	pop    edi
  66b4d3:	pop    esi
  66b4d4:	ret    0x4
  66b4d7:	mov    edx,DWORD PTR [esi]
  66b4d9:	mov    ecx,esi
  66b4db:	call   DWORD PTR [edx+0x20]
  66b4de:	test   eax,eax
  66b4e0:	je     0x66b4f2
  66b4e2:	mov    eax,DWORD PTR [esi]
  66b4e4:	mov    ecx,esi
  66b4e6:	call   DWORD PTR [eax+0x20]
  66b4e9:	mov    edx,DWORD PTR [eax]
  66b4eb:	pop    edi
  66b4ec:	pop    esi
  66b4ed:	mov    ecx,eax
  66b4ef:	jmp    DWORD PTR [edx+0x64]
  66b4f2:	mov    ecx,DWORD PTR [esi+0x9c]
  66b4f8:	test   ecx,ecx
  66b4fa:	je     0x66b503
  66b4fc:	pop    edi
  66b4fd:	pop    esi
  66b4fe:	jmp    0x667ff0
  66b503:	mov    edi,DWORD PTR [esp+0xc]
  66b507:	mov    esi,0x8a3028
  66b50c:	mov    ecx,0x10
  66b511:	rep movs DWORD PTR es:[edi],DWORD PTR ds:[esi]
  66b513:	pop    edi
  66b514:	pop    esi
  66b515:	ret    0x4
  6727d0:	mov    eax,DWORD PTR [esp+0x4]
  6727d4:	push   esi
  6727d5:	mov    esi,ecx
  6727d7:	push   eax
  6727d8:	lea    ecx,[esi-0x34]
  6727db:	call   0x66b020
  6727e0:	test   eax,eax
  6727e2:	jge    0x6727ea
  6727e4:	xor    al,al
  6727e6:	pop    esi
  6727e7:	ret    0x4
  6727ea:	mov    ecx,eax
  6727ec:	mov    eax,DWORD PTR [esi+0xa8]
  6727f2:	mov    edx,0x1
  6727f7:	shl    edx,cl
  6727f9:	pop    esi
  6727fa:	test   eax,edx
  6727fc:	setne  al
  6727ff:	ret    0x4
  6778b0:	push   esi
  6778b1:	mov    esi,ecx
  6778b3:	call   0x6eec90
  6778b8:	mov    eax,DWORD PTR [esi+0xbc]
  6778be:	test   eax,eax
  6778c0:	je     0x6778ee
  6778c2:	mov    cl,BYTE PTR [esi+0xb8]
  6778c8:	test   cl,cl
  6778ca:	je     0x6778ee
  6778cc:	mov    eax,DWORD PTR [eax+0x2c]
  6778cf:	push   eax
  6778d0:	call   0x723c90
  6778d5:	add    esp,0x4
  6778d8:	test   eax,eax
  6778da:	je     0x6778e7
  6778dc:	or     BYTE PTR [eax+0x4],0x10
  6778e0:	mov    ecx,eax
  6778e2:	call   0x728920
  6778e7:	mov    BYTE PTR [esi+0xb8],0x0
  6778ee:	pop    esi
  6778ef:	ret
