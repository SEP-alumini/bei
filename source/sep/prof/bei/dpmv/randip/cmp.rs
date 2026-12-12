#
#%
subroutine goodie()
integer outfd, output
integer ix,nx, iz, iseed, nz, degrees, quiz
real dx, xmin, xmax, tmax, x,t,z, x0,t0, v, rand01, alfa, ca, sa
call initpar()
from either:	integer iseed=1996, nz=30, nx=100, degrees=45, quiz=0
call hclose()
outfd = output()
call vpfilep( outfd)

tmax = 9.5;   xmax = 7.; xmin=-4
tmax = 9.0
dx =  xmax / (nx-1)
t0 = 0;	
x0= xmin
dx= (xmax-xmin)/(nx-1)
v = 1.01 * xmax/ sqrt( tmax*tmax - z*z)
v = v*1.41
v = 1.
call vpuorig( -1.+xmin, 0.)

if( quiz==0) {
	call vputext(  xmin/2, tmax+.45, 18, 0, 'Common Midpoint')
	call vputext( xmax+.1, tmax-.45, 14, 0, 'h')
	call vputext( .25     ,  .1    , 14, 0, 't')
	}

call vpuclip (xmin, .6, xmax, tmax)
call vpumove( xmin, tmax); 	call vpudraw( xmax, tmax)
call vpumove(   0., tmax); 	call vpudraw( 0., tmax-tmax)
call vpcolor(5)
call vpcolor(6)
do iz=1,nz {
	alfa = degrees *  2 * 3.14 / 360 * rand01(iseed) 
	ca = cos( alfa)
	sa = sin( alfa)
	z =  tmax * (.1 + .9*rand01(iseed))
	z =  tmax * rand01(iseed)
	call vppenup()
	do ix=1,nx {
		x = x0 + (ix-1)*dx
		t = sqrt( z*z + (ca*x/v)**2)
		if( x > -v*t)
		if( x <  v*t)
			call vpupendn(x, tmax-t)
		}
	}

call vpendplot(); call exit(0); end

real function rand01( iseed)
integer ia, im,       iseed
parameter(ia = 727,im = 524287)
iseed = mod(iseed*ia,im)
rand01 =(float(iseed) - 0.5)/float(im - 1)
return; end
