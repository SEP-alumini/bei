# Stack a line given v(z) or v0+alpha*z
#
# < in.H  Stack  [options] > out.H
#
#	2-axis is offset, 3-axis is midpoint
#	nearest neighbor interpolation.
#	alternate CMP types not here, see ~prof/s*n/Stack1.rs
#
#   Options:
#	adj=1	is stacking, =0 is modeling
#	nmo=0 is no weighting by using nmo0()
#	   =1 is    weighting by using nmo1()
#	velocity is either
#		v0=1.5	  v(z)=v0+alpha*z
#		alpha=0.  (use alpha=.5 for Gulf Coast.)
#	or velocity file (actually, stacking slowness)
#		slowfit=slowfit.H
#	n3=1
#%
integer n1, nx, nv, adj, conj,tetch
from history:	integer n1
from par:	integer adj=0
                   conj=adj

# from conj:	integer n2 : nv=1  : nx=20
if(conj==0) {
        if(hetch('n2','i',nv).eq.0)     call erexit('hetch n2:nv')
        if(tetch('n2','i',nx).eq.0)     nx=20
        call putch('nx = n2','i',nx)
        }
else {
        if(hetch('n2','i',nx).eq.0)     call erexit('hetch n2:nx')
        if(tetch('n2','i',nv).eq.0)     nv=1
        call putch('nv = n2','i',nv)
        }

allocate:	real gather(n1,nx), stack(n1), slow(n1)

subroutine doit( n1, nx, slow, gather, stack)
integer i1,      n1, nx, adj, i3, n3
real	gather(n1,nx), stack(n1), slow(n1), o1,d1,o2,d2
real	v0, alpha, t
integer isvelfile, n2vel, nmo,auxpar
character*80 filename

from history:	real	o1,d1, o2, d2
from history:	integer n3=1
from par:	integer adj=0, nmo=0

isvelfile = getch('slowfit','s',filename)
if( isvelfile > 0 ) {
        i1=  auxpar('n2'   ,'i', n2vel, 'slowfit')
        call putch( 'n2vel','i', n2vel)
        if     ( n2vel == n3 )  call putlin('one velocity for each midpoint')
        else if( n2vel == nx )  call putlin('one velocity for each offset?')
        else if( n2vel == 1  )  call putlin('one velocity for whole line')
        else                    call erexit('velocity_n2 != data_n[23]')
        if(      n2vel == nx )  call erexit('I cannot do v(h).')
        }
else {
        call putlin('Analytical v(z)')
        from par:       real    v0=1.5, alpha=.5
        do i1= 1, n1  { t = o1+(i1-1)*d1 + d1/2.
                if( alpha*t != 0. )
                      slow(i1) = 1./( v0 * sqrt( (exp(alpha*t)-1.)/(alpha*t) ) )
                else
                      slow(i1) = 1./ v0
                }
	}

call hclose()

	if( isvelfile>0  &&  n2vel != n3)  call sreed( 'slowfit', slow, 4*n1)

do i3= 1, n3 {		
	if( isvelfile>0  &&  n2vel == n3)  call sreed( 'slowfit', slow, 4*n1)

	if( adj != 0)
		call sreed( 'in', gather, n1*nx*4)
	else
		call sreed( 'in',  stack, n1*4)

	if(      nmo==0)
		call stack0( adj, 0, slow, o1,d1,o2,d2, n1,nx, stack, gather)
	else if( nmo==1)
		call stack1( adj, 0, slow, o1,d1,o2,d2, n1,nx, stack, gather)
	else
		call erexit('unknown weight option')

	if( adj != 0)
		call srite( 'out',  stack, n1*4)
	else
		call srite( 'out', gather, n1*nx*4)

	}
return; end

