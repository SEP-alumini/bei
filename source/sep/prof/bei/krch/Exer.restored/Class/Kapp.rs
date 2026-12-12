# Kirchhoff modeling and migration.
#	<in.H Kirchhoff conj= vel=vel.H > out.H
#		conj=0 means model.  conj=1 means migrate.
#%
integer n1, n2
from history:	integer n1, n2
allocate:	real  modl(n1,n2)
allocate:	real  data(n1,n2)
allocate:	real  vrms(n1)

subroutine doit( n1,n2, data, modl,vrms)
integer i,n1,n2,n3, conj, istart,iend,iangle
real modl(n1,n2), data(n1,n2), vrms(n1)
real velocity, t0,dt,dx,d3, angle
from par:	integer conj
from par:	real	velocity=1.5
from par:	integer istart=5,iend=90,iangle=5
from history:	real	o1:t0, d1:dt, d2:dx
d3=float(iangle)
to history:	real	o3:5.0, d3:d3
n3=(iend-istart)/iangle + 1
to history:	integer	n3:n3
call hclose()
call null(vrms, n1)
call sreed( 'vel', vrms, n1*4)
call null(data, n1*n2)
call null(modl, n1*n2)
if( conj == 0 )
	call sreed( 'in',  modl, n1*n2*4)
else
	call sreed( 'in',  data, n1*n2*4)
call slice('vrms.h',4,n1,1,vrms)
do i=1,n1
	vrms(i)=vrms(i)/2.

do i=istart,iend,iangle {
	angle=float(i)
	write(0,*) i/iangle,angle
	call kirchfast( conj, 0, vrms, angle, t0,dt,dx, n1,n2, modl, data)

	if( conj == 0 )
		call srite( 'out',  data, n1*n2*4)
	else
		call srite( 'out',  modl, n1*n2*4)
	}

return; end


