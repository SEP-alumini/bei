#
#
#	Program to interpolate (velocity) traces to a higher sample 
#	rate along the 1 axis.
#
#	Interp1.x <  in.H  ntrp=2    > out.H
#
#	ntrp =2	Number of times to interpolate (n1_out = n1_in * ntrp)
#
#
#
#	David E. Lumley,	9/20/92
#
#	keyword		velocity trace interpolation
#%


integer		n1,n2, ntrp, n1p
from history:	integer	n1, n2
from par:	integer ntrp
allocate:	real	trc1(n1), trc2(n1*ntrp)
n1p= n1*ntrp

subroutine submain(trc1, n1, ntrp,n1p, trc2)

integer		nt,nv, n1, ntrp,n1p, n2,n3
real		trc1(n1), trc2(n1p)
real		o1,d1, o1p,d1p, o2,d2, o3,d3, s
integer		i1,i1p,i2, i3, j

from history:	integer n1, n2
from either:	integer	n3=1
from history:	real	o1,d1, o2,d2, o3=0.0, d3=1.0

o1p= o1;  d1p= d1/float(ntrp); 

to history:	integer	n1, n2, n3
to history:	real	o1,d1, o2,d2, o3,d3

call hclose(0);

call putch('n1', 'i', n1p)
call putch('d1', 'f', d1p)

do i3=1,n3 {
do i2=1,n2 {

	call sreed('in', trc1, 4*n1)

	do i1=1,n1 {
		if( i1.lt.n1) { 
		  s= (trc1(i1+1)-trc1(i1))/d1
		}
		i1p= (i1-1)*ntrp + 1
		trc2(i1p)= trc1(i1)
		do j= 1,ntrp-1 {
		  trc2(i1p+j)= trc1(i1) + s*float(j)*d1p
		}
	}
	trc2(n1p)= trc2(n1p-1)
		  
	call srite('out', trc2, 4*n1p)

} }

return;	end  

