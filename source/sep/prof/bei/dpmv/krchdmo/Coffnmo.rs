# Apply nmo to a common-offset plane
#	<in.H Coffnmo adj=  velocity=2.0 > out.H
#		adj=0 means nmi(model)  adj=1 means perform nmo
# Jim Black
#%
integer n1,n2,n3
from history:	integer n1, n2, n3
allocate:	real  modl(n1,n2)
allocate:	real  data(n1,n2)
allocate:	real  slowness(n1)

subroutine doit( n1,n2,n3,slowness, data, modl)
integer i1,i2,i3,n1,n2,n3,adj,noffs,CDPtype, mute
real modl(n1,n2), data(n1,n2), slowness(n1)
real velocity, t0,dt,dx,offset,h,doff,off0
real    tp,tm, slope0, slopep, slopem
from par:	integer adj, mute
from par:	real	velocity=2.0
from history:	real	o1:t0, d1:dt, d2:dx, d3:doff, o3:off0
from history: 	integer CDPtype=1
from par:       integer mute=0
if( mute > 0) {
        from par: real tp=.150, tm=.150, slope0=1./1.45, slopep=slope0, slopem=0
        }
call hclose()

do i1=1, n1 
  slowness(i1) = 1. / velocity		# Currently limited to const velocity!

do i3=1, n3 {
  if( adj == 0 )
	call sreed( 'in',  modl, n1*n2*4)  # Read in common-offset plane
  else
	call sreed( 'in',  data, n1*n2*4)

					   # Perform nmo on entire plane
do i2=1, n2 {
  offset = off0 + (doff/CDPtype)*( (i2-1) - ((i2-1)/CDPtype) * CDPtype )
  offset = offset + (i3-1) * doff

  if( adj!=0)
    if( mute > 0) call mutter1( tp,slope0,slopep, t0,dt,offset, data(1,i2),n1)

  call nmo1( adj, 0, slowness, offset, t0,dt, n1, modl(1,i2), data(1,i2))

  if( adj==0)
    if( mute > 0) call mutter1( tp,slope0,slopep, t0,dt,offset, data(1,i2),n1)
  }

  if( adj == 0 )
	call srite( 'out',  data, n1*n2*4)
  else
	call srite( 'out',  modl, n1*n2*4)
}
return; end
