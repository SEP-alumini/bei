#
#% Fig 1.1-7d
subroutine fun( )
integer it,nt, ix,nx, iz,nz, ib,nb, it0, iz0, ix0
real v,t,z,sqrt,x,x0,arg,theta, r
real data(300,64), b(9), tras, xras
data b/1.,8.,28.,56.,70.,56.,28.,8.,1./
tras=  .02;	xras=.12
nt=20;	nx=64;	nz=300;	nb=9; v=1.
call putch('n1','i',nz)
call putch('n2','i',nx)
call putch('n3','i',1)
call putch('d1','f',tras)
call putch('d2','f',xras)
call putch('esize','i',4)
call hclose()
do ix=1,nx
	do iz=1,nz
		data(iz,ix) = 0.
do it = 1, nt {
	it0 = (it*nz)/nt
	x0 = it0 / sin( 6.283*45./360.)
	#for( theta=-89.95; theta<89.95; theta=theta+.1) {
	theta=-89.95
	while(  theta<89.95 ) {
		z =      it0 * cos (6.28*theta/360.)
		x = x0 + it0 * sin (6.28*theta/360.)
		ix = x * tras/xras
		iz0 =  z
		r = sqrt((x-x0)**2+z*z)
		do ib=1,nb {
			iz = iz0+ib-1
			if(iz>1 && iz <= nz)
				if( ix>0 && ix <=nx)
					data(iz,ix) = data(iz,ix) + b(ib)*r
			}
		theta=theta+.1
		}
	}
call srite('out',data,4*nz*nx)
call exit(0); end
