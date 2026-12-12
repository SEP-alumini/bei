real v,t,z,sqrt,x,H,dt, tmax
H=6.			# height of top of frame
z=1.5; v=1.;	dx=.02;	dt=.1;	tmax=4.
tmax=3.
call initpar()
call vpfile ('junk.v')
call vpuorig ( -3., 0.)
call vpuclip ( -2.-dx/2 ,H-tmax-dt/2, 2.+dx/2, H+.05)
call vpfat ( 2)
call vpumove (-2.,H-0.);  call vpudraw (2.,H-0)
call vpumove ( 0.,H-0.);  call vpudraw (0.,H-5)
call vpfat ( 0)
call vputext( 1.8, H-       0.3, 5, 0, 'x')	
call vputext( 0.15,H- tmax+.03 , 5, 0, 't')	

call vppenup ()
#for( x=-2.+dx/2.; x<2.; x=x+dx) {
x=-2.+dx/2.
while( x<2. ) {
	t = sqrt( z**2 + x**2)/v
	call vpupendn (x, H-t)
	x=x+dx
	}

call vppenup ()
#for( x=-2.+dx/2.; x<2.; x=x+dx) {
x=-2.+dx/2.
while( x<2. ) {
	t = sqrt( z**2 + x**2)/v  - dt
	call vpupendn (x, H-t)
	x=x+dx
	}

#for( t=z; t<tmax; t=t+dt ) {
t=z
while( t<tmax ) {
	xin  =sqrt(  t    **2 - z**2)
	xout =sqrt( (t+dt)**2 - z**2)
	call vpumove( xin , H-t)
	call vpudraw( xout, H-t)
	call vpumove(-xin , H-t)
	call vpudraw(-xout, H-t)
	t=t+dt
	}

x=x-dx

#call vpuarea( xx, tt, na, 2, 4, 4)
#do i=1,na
#	call vpupendn (xx(i), tt(i) )
call vpendplot ()
call exit(0)
end


