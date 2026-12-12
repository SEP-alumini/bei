#
#% Fig 1.1-7c

subroutine goodie( )
integer it,nt, ix,nx, iz,nz, ib,nb, it0, iz0, ix0
real v,t,z,sqrt,x,x0,arg,theta
real data(300,64), b(600), tras, xras
tras=.02;	xras=.12
nt=300;	nx=64; nb=50; v=1.

nz=15; nz=12

call putch('n1','i',nt)
call putch('n2','i',nx)
call putch('n3','i',1)
call putch('d1','f',tras)
call putch('d2','f',xras)
call putch('esize','i',4)
call hclose()

do ib=1,nb
	b(ib) = exp(-3.*ib/20.) * sin ( ib*6.28 /20. )
do ix=1,nx
	do it=1,nt
		data(it,ix) = 0.
do iz = 1, nz {
	iz0 = (iz*nt)/nz
	x0 =  iz0 * tan( 6.283*45./360.)
	do ix = 1,nx {
		x = ix * xras/tras
		it0 = sqrt( iz0*iz0 + (x-x0)**2 )
		do ib=1,nb {
			it = it0+ib-1
			if(it <= nt)
				data(it,ix) = data(it,ix) + b(ib)
			}
		}
	}
call srite('out',data,4*nt*nx)
call exit(0); end
