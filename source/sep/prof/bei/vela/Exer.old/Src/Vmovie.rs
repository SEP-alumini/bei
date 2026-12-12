# 
#	NMO stacking velocity transform MOVIE over ONE CMP gather
#
# 	Vmovie < in.H  par=  > out.H
#
#
#	v0  	first stacking velocity value
#
#	dv  	velocity sample interval
#
#	nv  	number of stacking velocities = # of movie frames
#
#	ialt=0 	    then near offset trace coord xh0 = o2
#		=1, then xh0 alternates between o2, and o2+d2/2.
#
#
#	David E. Lumley, 	4/19/93
#
#%	keyword	velocity movie nmo scans semblance


integer 	n1,n2,n3, nt,nx, nv 
from history:	integer	n1:nt, n2:nx
from par:	integer	nv=n2
allocate:	real 	cmp(nt,nx), cmp2(nt,nx), vscan(nt,nv)



subroutine submain(cmp,cmp2,nt,nx, nv,vscan)

integer		nt,nx,nv 
real 		cmp(nt,nx), cmp2(nt,nx), vscan(nt,nv)
integer		n1,n2, n3,i3, ialt, iv, it, esize
real		o1,d1,t0,dt, o2,d2,x0,dx, v0,dv, o3,d3, xh0, vnmo
character*80	filename

from history:	real	o1, d1
from history:	real	o2, d2
from par:	real	v0, dv
from par:	integer	ialt=0

esize=4
n3= nv; o3=v0; d3=dv;

if( getch('f_nmo','s',filename) != 0){
        call auxputch( 'n1','i',nt, 'f_nmo')
        call auxputch( 'n2','i',nx, 'f_nmo')
        call auxputch( 'n3','i',nv,  'f_nmo')
        call auxputch( 'o1','f',o1, 'f_nmo')
        call auxputch( 'd1','f',d1, 'f_nmo')
        call auxputch( 'o2','f',o2, 'f_nmo')
        call auxputch( 'd2','f',d2, 'f_nmo')
        call auxputch( 'o3','f',v0, 'f_nmo')
        call auxputch( 'd3','f',dv, 'f_nmo')
        call auxputch( 'esize','i',esize, 'f_nmo')
        call auxputch( 'label1','s','time (s)','f_nmo')
        call auxputch( 'label2','s','offset (km)','f_nmo')
}


t0= o1;	dt= d1;
x0= o2;	dx= d2;
o2= v0;	d2= dv;
n1= nt;	n2= nv;

to history:	integer n1, n2, n3
to history:	real 	o1,d1, o2,d2, o3,d3 
call putch('label2','s','velocity (km/s)')




call hclose(0)


n3= 1;
do i3=1,n3 {

	# Read CMP gather...
	call sreed('in', cmp, nt*nx*4)

	xh0= x0
	if( ialt .eq. 1 ) {
	  if( i3/2*2 .eq. i3 )  xh0= x0 + dx/2.
	}

	do iv=1,nv { do it=1,nt { vscan(it,iv)= 0. } }

	# Loop over NMO velocities...
	do iv=1,nv {

		vnmo= (iv-1)*dv + v0
		call vmovie(cmp,nt,nx, t0,dt, xh0,dx, vnmo,iv, nv, cmp2,vscan)

		# Write a velocity movie frame...
		call srite('out', vscan, nt*nv*4)

		# Write a NMO'ed CMP movie frame...
		call srite('f_nmo', cmp2, nt*nx*4)

		write(0,*) ' completed Vmovie frame', iv, '     of', nv
	}


}

return; end
