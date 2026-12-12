# Kirchhoff dmo and "modelling"
#	<in.H Dmo adj=1 velocity=  > out.H
#	adj=0 means model.  
#	adj=1 means perform dmo
#%
integer n1, n2,n3
from history:	integer n1, n2, n3
allocate:	real  modl(n1,n2)
allocate:	real  data(n1,n2)

subroutine doit( n1,n2,n3,data, modl)
integer i1,i2,i3,n1,n2,n3,adj,noffs
real modl(n1,n2), data(n1,n2)
real velocity, t0,dt,dx,offset,h,doff,off0
from par:	integer adj=1
from par:	real	velocity
from history:	real	o1:t0, d1:dt, d2:dx, d3:doff, o3:off0
call hclose()
do i3=1, n3 {
  offset = off0 + (i3-1) * doff	
  h = abs( offset / 2.) + doff/2.	# untested
  h = abs( offset / 2.) 		# in book
  if( adj == 0 )
	call sreed( 'in',  modl, n1*n2*4)
  else
	call sreed( 'in',  data, n1*n2*4)

  call dmokirch( adj, 0, velocity/2., h, t0,dt,dx, modl, n1,n2, data)

  if( adj == 0 )
	call srite( 'out',  data, n1*n2*4)
  else
	call srite( 'out',  modl, n1*n2*4)
}
return; end
