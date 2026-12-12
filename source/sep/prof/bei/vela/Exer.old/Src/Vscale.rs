#
#
#	Program to preprocess vscans before velocity picking
#
#	Vscale.x <  in.H  par=    > out.H
#
#
#	twind=0.5:	window length in sec to find peak abs amp for scaling
#
#
#
#	David E. Lumley,	9/20/92
#
#	keyword		velocity scale process scan pick
#%


integer		n1,n2
from history:	integer	n1, n2
allocate:	real	vscan1(n1,n2), vscan2(n1,n2)


subroutine submain(vscan1, n1,n2, vscan2)

integer		nt,nv, n1,n2,n3
real		vscan1(n1,n2), vscan2(n1,n2)
real		o1,d1, o2,d2, o3,d3
integer		it,iv, i3
real		t0,dt, v0,dv, twind


from either:	integer	n3=1
from history:	real	o1,d1, o2,d2, o3=0.0, d3=1.0
from par:	real	twind=0.5

to history:	integer	n1, n2, n3
to history:	real	o1,d1, o2,d2, o3,d3
to history:	real	twind

call hclose(0);

nt= n1;	nv= n2;	dt= d1;

do i3=1,n3 {

	call sreed('in', vscan1, 4*nt*nv)

	call vscale(vscan1,nt,nv, dt,twind, vscan2)

	call srite('out', vscan2, 4*nt*nv)

}

return;	end  

