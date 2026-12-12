# 
#	NMO correction with velocity function Vnmo(t)
#
# 	Nmo.x < in.H  par=  f_vel=   > out.H
#
#	ialt =	0	don't alternate near trace offset
#	     =	1	alternate near trace offset (if dxs = dxr)
#
#	f_vel=		NMO stacking velocity file  (e.g., vel.H)
#
#
#
#	keyword NMO 
#
#	david	5/93
#%	end self-doc


integer 	n1,n2,n3 
from history:	integer	n1, n2
from either:	integer	n3=1
allocate:	real 	cmp(n1,n2), vel(n1), flat(n1,n2)



subroutine submain(cmp,vel, n1,n2,n3, flat)

integer 	n1,n2,n3, nt,nx,nv 
real 		cmp(n1,n2), vel(n1), flat(n1,n2)
integer		it,ix, i3, iv, ialt,idiv
real		o1,d1,t0,dt, o2,d2,x0,dx, o3,d3, xh0 

from aux:	f_vel	integer	n2:nv=1
from par:	integer	ialt=0, nv=nv
from history:	real	o1,d1, o2,d2, o3=0,d3=1

nt= n1;		nx= n2;
t0= o1;		dt= d1;
x0= o2;		dx= d2;

to history:	integer n1,n2,n3
to history:	real 	o1,d1, o2,d2, o3,d3 

call hclose(0)

idiv=n3/10

do i3=1,n3 {


	call sreed('in', cmp, nt*nx*4)

	if( i3 .le. nv ) { call sreed('f_vel', vel, nt*4) }

	xh0= x0
	if( ialt .eq. 1 ) {
	  if( i3/2*2 .eq. i3 )  xh0= x0 + dx/2.
	}

	call nmo(cmp,vel, nt,nx, t0,dt, xh0,dx, flat)

	call srite('out', flat, 4*nt*n2)

	if(i3/idiv*idiv.eq.i3) write(0,*) '  NMO-corrected cmp',i3,'    of',n3
}

return; end
