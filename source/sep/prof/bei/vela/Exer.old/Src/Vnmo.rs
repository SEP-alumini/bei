# 
#	NMO stacking velocity transform
#
# 	Vnmo.x < in.H  par=  > out.H
#
#
#	v0  	first stacking velocity value
#
#	dv  	velocity sample interval
#
#	nv  	number of stacking velocities 
#
#	ialt=0 	    then near offset trace coord xh0 = o2
#		=1, then xh0 alternates between o2, and o2+d2/2.
#
#
#	David E. Lumley, 	9/17/92
#
#%	end self-doc


integer 	n1,n2,n3, nt,nx, nv 
from history:	integer	n1:nt, n2:nx
from par:	integer	nv=n2
allocate:	real 	cmp(nt,nx), vscan(nt,nv)



subroutine submain(cmp,nt,nx, nv,vscan)

integer		nt,nx,nv 
real 		cmp(nt,nx), vscan(nt,nv)
integer		n1,n2, n3,i3, ialt
real		o1,d1,t0,dt, o2,d2,x0,dx, v0,dv, o3,d3, xh0 

from either:	integer	n3=1
from history:	real	o1, d1
from history:	real	o2, d2
from par:	real	v0, dv
from par:	integer	ialt=0

t0= o1;	dt= d1;
x0= o2;	dx= d2;
o2= v0;	d2= dv;
n1= nt;	n2= nv;

to history:	integer n1, n2, n3
to history:	real 	o1,d1, o2,d2 

call putch('label2','s','velocity (km/s)')

call hclose(0)


do i3=1,n3 {

	call sreed('in', cmp, nt*nx*4)

	xh0= x0
	if( ialt .eq. 1 ) {
	  if( i3/2*2 .eq. i3 )  xh0= x0 + dx/2.
	}
	call vnmo(cmp,nt,nx, t0,dt, xh0,dx, v0,dv,nv, vscan)

	call srite('out', vscan, nt*nv*4)

	write(0,*) ' completed Vnmo scan', i3, '     of', n3
}

return; end
