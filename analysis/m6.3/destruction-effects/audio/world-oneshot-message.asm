
D:/NFS MW/Need for Speed Most Wanted 2005/speed.exe:     file format pei-i386


Disassembly of section .text:

006e85f0 <.text+0x2e75f0>:
  6e85f0:	64 a1 00 00 00 00    	mov    %fs:0x0,%eax
  6e85f6:	8a 0d d8 8e 98 00    	mov    0x988ed8,%cl
  6e85fc:	6a ff                	push   $0xffffffff
  6e85fe:	68 4e e7 87 00       	push   $0x87e74e
  6e8603:	50                   	push   %eax
  6e8604:	b8 01 00 00 00       	mov    $0x1,%eax
  6e8609:	84 c8                	test   %cl,%al
  6e860b:	64 89 25 00 00 00 00 	mov    %esp,%fs:0x0
  6e8612:	75 38                	jne    0x6e864c
  6e8614:	09 05 d8 8e 98 00    	or     %eax,0x988ed8
  6e861a:	68 18 04 8b 00       	push   $0x8b0418
  6e861f:	c7 44 24 0c 00 00 00 	movl   $0x0,0xc(%esp)
  6e8626:	00 
  6e8627:	e8 14 3c ee ff       	call   0x5cc240
  6e862c:	8b 4c 24 14          	mov    0x14(%esp),%ecx
  6e8630:	a3 d4 8e 98 00       	mov    %eax,0x988ed4
  6e8635:	89 01                	mov    %eax,(%ecx)
  6e8637:	83 c4 04             	add    $0x4,%esp
  6e863a:	8b c1                	mov    %ecx,%eax
  6e863c:	8b 0c 24             	mov    (%esp),%ecx
  6e863f:	64 89 0d 00 00 00 00 	mov    %ecx,%fs:0x0
  6e8646:	83 c4 0c             	add    $0xc,%esp
  6e8649:	c2 04 00             	ret    $0x4
  6e864c:	8b 0d d4 8e 98 00    	mov    0x988ed4,%ecx
  6e8652:	8b 44 24 10          	mov    0x10(%esp),%eax
  6e8656:	89 08                	mov    %ecx,(%eax)
  6e8658:	8b 0c 24             	mov    (%esp),%ecx
  6e865b:	64 89 0d 00 00 00 00 	mov    %ecx,%fs:0x0
  6e8662:	83 c4 0c             	add    $0xc,%esp
