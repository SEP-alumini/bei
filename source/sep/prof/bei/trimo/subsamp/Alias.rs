# make alias figure
#% alias figure 3.5inch*300dots/inch=1050
integer nx,nt
from par:	integer n1:nt=600, n2:nx=24
allocate:	real data(nt,nx), wave(nt)

subroutine doit( nt,nx,data,wave )
integer it0, it,nt,ix,nx
real data(nt,nx), wave(nt)
real cycles, x
from par:	real cycles=35
call putch("n1",'i',nt)
call putch("n2",'i',nx)
call hclose()
do it = 1,nt
	do ix=1,nx
		data(it,ix)=0.
do it = 1,nt
	wave(it) = sin(6.28*it*cycles/nt) * exp( - 3.*(it+1.)/nt )
do ix = 1,nx {
	x = (ix-3)*nt/30.
	x = (.75*(ix-1.)*nt)/nx
	it0 = sqrt( (nt/3.)**2 + x*x )
	do it = it0, nt {
		data(it,ix) = wave(1+it-it0)
		}
	}
do ix=1,nx
	call srite( 'out', data(1,ix), 4*nt )
call exit(0);	end
