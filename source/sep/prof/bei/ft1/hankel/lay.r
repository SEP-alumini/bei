real v,t,z,sqrt,x,H,dt, tmax
H=6.			# height of top of frame
na=0;	
v=1.;	dx=.02;	dt=.2;	tmax=4.; dy=.3
call initpar()
call vpfile ('junk.v')
call vpuorig ( -3., 0.)
#call vpuclip ( -2.-dx/2 ,H-tmax-dt/2, 2.+dx/2, H+.05)
call vpfat ( 2)
call vpumove (-2.,H-0.);  call vpudraw (2.,H-0)
call vpumove (0,H-0.);  call vpudraw (0.,H-tmax)
call vpfat ( 0)
call vputext( 1.8, H-       0.3, 5, 0, 'x')	
call vputext( 0.15,H- tmax+.03 , 5, 0, 't')	

call vpuclip ( -2.-dx/2 ,H-tmax-dt/2+.5, 2.+dx/2, H+.05)
z=2.5 

	#for( y=-4.+dy/2.; y<4.; y=y+dy) { call vppenup ()
	#for( x=-2.+dx/2.; x<2.; x=x+dx) {
	y=-4.+dy/2.; while( y<4. ) { call vppenup ()
	x=-2.+dx/2.; while( x<2. ) {
		t = sqrt(z**2+ (x-y)**2 )/v
		call vpupendn (x, H-t)
		y=y+dy
		x=x+dx
		}}
call vpendplot ()
call exit(0)
end


