
D:/NFS MW/Need for Speed Most Wanted 2005/speed.exe:     file format pei-i386


Disassembly of section .text:

0066a6a0 <.text+0x2696a0>:
  66a6a0:	56                   	push   %esi
  66a6a1:	8b 74 24 08          	mov    0x8(%esp),%esi
  66a6a5:	66 8b 46 1e          	mov    0x1e(%esi),%ax
  66a6a9:	66 85 c0             	test   %ax,%ax
  66a6ac:	7c 2f                	jl     0x66a6dd
  66a6ae:	0f b6 76 16          	movzbl 0x16(%esi),%esi
  66a6b2:	33 d2                	xor    %edx,%edx
  66a6b4:	85 f6                	test   %esi,%esi
  66a6b6:	7e 25                	jle    0x66a6dd
  66a6b8:	0f bf c0             	movswl %ax,%eax
  66a6bb:	8d 04 40             	lea    (%eax,%eax,2),%eax
  66a6be:	c1 e0 04             	shl    $0x4,%eax
  66a6c1:	8d 44 08 10          	lea    0x10(%eax,%ecx,1),%eax
  66a6c5:	8b 4c 24 0c          	mov    0xc(%esp),%ecx
  66a6c9:	8d a4 24 00 00 00 00 	lea    0x0(%esp),%esp
  66a6d0:	39 48 28             	cmp    %ecx,0x28(%eax)
  66a6d3:	74 0a                	je     0x66a6df
  66a6d5:	42                   	inc    %edx
  66a6d6:	83 c0 30             	add    $0x30,%eax
  66a6d9:	3b d6                	cmp    %esi,%edx
  66a6db:	7c f3                	jl     0x66a6d0
  66a6dd:	33 c0                	xor    %eax,%eax
  66a6df:	5e                   	pop    %esi
  66a6e0:	c2 08 00             	ret    $0x8
