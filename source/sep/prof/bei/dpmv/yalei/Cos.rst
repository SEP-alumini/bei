# Constant offset migration and modelling
#	<in.H Cosmig adj= velocity=  > out.H
#		adj=0 means model.  adj=1 means perform dmo
#%
integer n1, n2,n3
from history:	integer n1, n2, n3
allocate:	real  modl(n1,n2)
allocate:	real  data(n1,n2)
allocate:	real  vofz(n1)

subroutine doit( n1,n2,n3,vofz, data, modl)
integer i1,i2,i3,n1,n2,n3,adj,noffs
real modl(n1,n2), data(n1,n2), vofz(n1)
real velocity, t0,dt,dx,offset,h,doff,off0
from par:	integer adj
from par:	real	velocity
from history:	real	o1:t0, d1:dt, d2:dx, d3:doff, o3:off0
call hclose()
do i1=1,n1
	vofz(i1) = velocity
do i3=1, n3 {
  offset = off0 + (i3-1) * doff	
  if( getch('h','f',h) == 0 )		# possible command line override of h
	  h = offset / 2.
  if( adj == 0 )
	call sreed( 'in',  modl, n1*n2*4)
  else
	call sreed( 'in',  data, n1*n2*4)

  call flathyp( adj, 0, vofz,     h, t0,dt,dx, modl, n1,n2, data)

  if( adj == 0 )
	call srite( 'out',  data, n1*n2*4)
  else
	call srite( 'out',  modl, n1*n2*4)
}
return; end
