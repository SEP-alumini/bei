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
from param:	integer adj
from param:	real	velocity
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

#  call cosmig( adj, 0, velocity/2, h, t0,dt,dx, modl, n1,n2, data)
  call flathyp( adj, 0, vofz,     h, t0,dt,dx, modl, n1,n2, data)

  if( adj == 0 )
	call srite( 'out',  data, n1*n2*4)
  else
	call srite( 'out',  modl, n1*n2*4)
}
return; end


## Flat topped hyperbolas and constant-offset section migration
##
#subroutine flathyp(   adj, add, vel    , h, t0,dt,dx, modl,nt,nx, data)
#integer ix,iz,it,ib,  adj, add,                            nt,nx
#real t,t1,t2, amp,a1,a2, z,b,   vel(nt), h, t0,dt,dx, modl(nt,nx),data(nt,nx)
#call adjnull(        adj, add,                        modl,nt*nx, data,nt*nx)
#do ib= -nx, nx {	b = dx * ib 		# b = midpt separation y-y0
#    do iz= 2, nt {	z = t0 + dt * (iz-1)	# z = zero-offset time
#	t = .5 * ( sqrt( z**2 +((b-h)*2/vel(iz))**2) +
#	           sqrt( z**2 +((b+h)*2/vel(iz))**2)   )
#	it = 1.5 + (t - t0) / dt
#     if( it > nt )                     break
#	amp = (z/t)/ sqrt(t)
#	do ix= max0(1, 1-ib),  min0(nx, nx-ib)
#		 if( adj == 0 )
#			data(it,ix+ib)= data(it,ix+ib) + modl(iz,ix   ) * amp
#		 else
#			modl(iz,ix   )= modl(iz,ix   ) + data(it,ix+ib) * amp
#	}
#    }
#return; end
