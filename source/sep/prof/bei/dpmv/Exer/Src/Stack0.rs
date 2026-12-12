# 
#	CMP stack with NO velocity function -- straight stack!! 
#
# 	Stack < in.H  par=  > out.H
#
#
#
#
#	David E. Lumley, 	9/17/92
#
#%	keyword stack
#


integer 	n1,n2,n3 
from history:	integer	n1, n2
from either:	integer	n3=1
allocate:	real 	cmp(n1,n2), stk(n1)



subroutine submain(cmp, n1,n2,n3, stk)

integer 	n1,n2,n3, nt,nx,nv 
real 		cmp(n1,n2), stk(n1)
integer		it,ix, i3, idiv
real		o1,d1,t0,dt, o2,d2,x0,dx, o3,d3, xh0 

from history:	real	o1,d1, o2,d2, o3=0,d3=1

nt= n1;		nx= n2;
t0= o1;		dt= d1;
x0= o2;		dx= d2;

to history:	integer n1 
to history:	real 	o1,d1 

call putch('n2','i',n3)
call putch('n3','i',1)
call putch('o2','f',o3)
call putch('d2','f',d3)
call putch('o3','f',0.0)
call putch('d3','f',1.0)
call putch('label2','s','midpoint (km)')

call hclose(0)


idiv= n3/10

do i3=1,n3 {

	call sreed('in', cmp, nt*nx*4)

	do it=1,nt { stk(it)= 0. }

	do ix=1,nx { do it=1,nt {

		stk(it)= cmp(it,ix) + stk(it)

	} }

	call srite('out', stk, nt*4)

	if(i3/idiv*idiv .eq. i3) {
	  # write(0,*) '  stacked cmp',i3,'    of',n3
	}

}

return; end
