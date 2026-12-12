#	Purpose:Draws raypath geometry for a dipping
#		reflector at zero offset
#	Author: Jim Black
#
#	reflector.x par=parafile.p out=file.v 
#
# FILES:
#	INPUT:	
#	OUTPUT:
#		stdout:	vplot file
#		
# PARAMETERS:
#	FROM INPUT:
#	FROM PAR:
#		xll,yll,xur,yur the true coordinates of the vplot
#		plotcol=6 	color of plot
#		plotfat=1	fat of plot
#		wantframe=0	=0 no frame; =1 frame
#		option=		=1 zero-offset experiment above reflector
#				=2 kinematics at one shot location
#				=3 illustration of Tuchel's law
#		animate=0	=0 no animation
#				=1 animation
#		y=0.5		singled-out midpoint
#		d=1.4		slant distance from mipoint y to reflector
#		v=2.0		velocity
#		theta=30.	dip angle
#		arcln=30.	degrees of arc in wavefront sketches 
#		narcs=3		no. arcs of circles to draw on one-way path
#		nangles=11	number of samples per arc
#
# Author: Jim Black
# Date:	  July, 1992
# NOTE:
#% end of self doc
#
#-------------
# keyword: zero-offset geometry dip reflector
#-------------
integer nangles,narcs

from par:       integer nangles=11, narcs=3

allocate:       real xval(nangles,2*narcs),zval(nangles,2*narcs)


subroutine submain(xval,zval,nangles,narcs)

integer nangles,narcs,iarc,iang
real xval(nangles,2*narcs), zval(nangles,2*narcs)
integer plotcol,plotfat,fat
integer wantframe,option,animate
integer outfd, output
real xll,yll,xur,yur
real xstart,zstart,xend,zend
real xmin,zmin,xmax,zmax,slop,surface
real xcenter,zcenter,xscale,zscale
real y,v
real x,z,x1,z1,d,xs,zs,xr,zr,xc,zc,xsp,zsp,xp,zp
real xs1,zs1,xr1,zr1,d1
real xs2,zs2,xr2,zr2,d2
real degrad,theta,tanth,sinth,costh,arcln,dth,radius,drad,arcmin,phi
character*50 out

surface=0.

# PARAMETERS
#    INPUT 
	from par:	integer plotcol=6,plotfat=1
	from par:	integer wantframe=0,option,animate=0
	from par:	real xll=1.705,yll=1.37,xur=11.945,yur=8.87
	from par:	real y=0.5,d=1.4,v=2.0,theta=30,arcln=30.


# CHECK

# FILES
#   INPUT

#   OUTPUT
	outfd = output()
	if(getch('out','s',out) == 0)
	   call vpfilep(outfd)
	else
	   call vpfile(out)

	call hclose()

# CALCULATION 
	#set parameters
#		 			Origin is at midpoint
	degrad = 4.*atan(1.)/180.
	theta = theta*degrad
	tanth = tan(theta)
	sinth = sin(theta)
	costh = cos(theta)

	dth = arcln*degrad/(nangles-1)
	arcmin = -arcln / 2. * degrad
	drad = d / (narcs + 1)

	xs = y					# Shotpoint
	zs = surface
	xr = xs - d*sinth 			# Reflection point
	zr = zs + d*costh 
	xc = xr					# Migrated location
	zc = surface
	xsp = y  - 2*d*sinth			# Image shotpoint
	zsp = surface + 2*d*costh

	xs1= y + d/2.				# Second shotpoint
	zs1= surface
	d1 = d + (xs1-xs)*sinth			# Second Reflection point
	xr1= xs1 - d1*sinth 			
	zr1= zs1 + d1*costh 

	xs2= y - d/2.				# Third shotpoint
	zs2= surface
	d2 = d + (xs2-xs)*sinth			# Third Reflection point
	xr2= xs2 - d2*sinth 			
	zr2= zs2 + d2*costh 
						# For Tuchel's Law
	xp = xs + (xs1-xs)*costh*costh
	zp = zs + (xs1-xs)*costh*sinth


	slop = 0.05*d
	xmin = -2.
	zmin = 0.
	xmax =  2.
	zmax = 3.
	xcenter=0.5*(xmin+xmax)
	zcenter=0.5*(zmin+zmax)
#						dipping-reflector parameters
	xstart = xc - d
	xstart = max(xstart,xmin)
	xend = xc + d
	xend = min(xend,xmax)
	zstart = surface + d/costh + tanth * (xstart-y)
	zend = surface + d/costh + tanth * (xend-y)

#						Pre-compute arcs of circles

#						Downgoing wavefronts
	radius = 0.
	do iarc = 1, narcs {
	  radius = radius + drad
	  do iang = 1,nangles {
	    phi = arcmin + (iang - 1) * dth
	    xval(iang,iarc) = xs - radius * sin(theta+phi)
	    zval(iang,iarc) = zs + radius * cos(theta+phi)
	}}
#						Upcoming wavefronts
	radius = d + drad/2.
	do iarc = narcs + 1, 2*narcs {
	  radius = radius + drad
	  do iang = 1,nangles {
	    phi = arcmin + (iang - 1) * dth
	    xval(iang,iarc) = xsp + radius * sin(theta+phi)
	    zval(iang,iarc) = zsp - radius * cos(theta+phi)
	}}



# 						set vplot scales
	call vporig(xll,yur)
	call vpuorig(xmin,zmin)
        xscale = (xur-xll)/(xmax-xmin)
        zscale = -(yur-yll)/(zmax-zmin)
	call vpscale(xscale,zscale)
#						Text centering
        call vptjust(4,1)
#					BEGIN DRAWING  
#					-------------

# 					draw surface
	fat = 2*plotfat
	call vpfat(fat)

	call vpcolor(7)
	x = xmin
	z = surface
	call vpumove(x,z)
	x = xmax
	z = surface
	call vpudraw(x,z)

# 					draw dipping reflector
	call vpcolor(2)
	x=xstart
	z=zstart
	call vpumove(x,z)
	x=xend
	z=zend
	call vpudraw(x,z)
	call vpdash(0.,0.,0.,0.)
#					indicate angle theta

	call vpcolor(5)
	call vputext(xend-5*slop,  zend-0.5*slop,8,0,'\F9 q')

	call vpcolor(7)
	call vpdash(.1,.1,.1,.1)
	x=xend
	z=zend
	call vpumove(x,z)
	x=xend-0.5*d
	z=zend
	call vpudraw(x,z)
	call vpdash(.0,.0,.0,.0)

# 					main zero-offset raypath
	call vpcolor(4)

#					Shot to reflection point
	x = xs
 	z = surface
	x1 = xr
	z1 = zr
 	call vpuarrow(x,z,x1,z1,0.02*zmax)
	
#					reflection point to geophone
	x = xr
	z = zr
	x1 = xs
	z1 = surface
 	call vpuarrow(x,z,x1,z1,0.02*zmax)
	
# 					option-specific drawing 
#					-----------------------
#
#					option=1 ==> reflection experiments
	if (option == 1) {		
          call vpcolor(5)
          call vpfat(plotfat)
          call vputext(xs, zs -slop,8,0,'S\s60 \_2')
          call vputext(xs1,zs1-slop,8,0,'S\s60 \_3')
          call vputext(xs2,zs2-slop,8,0,'S\s60 \_1')
          call vputext(xr,zr+3.0*slop,8,0,'R\s60 \_2')
          call vputext(xr1,zr1+3.0*slop,8,0,'R\s60 \_3')
          call vputext(xr2,zr2+3.0*slop,8,0,'R\s60 \_1')
#					  second shotpoint
          call vpcolor(4)
 	  call vpuarrow(xs1,zs1,xr1,zr1,0.02*zmax)
 	  call vpuarrow(xr1,zr1,xs1,zs1,0.02*zmax)

#					  third shotpoint
          call vpcolor(4)
 	  call vpuarrow(xs2,zs2,xr2,zr2,0.02*zmax)
 	  call vpuarrow(xr2,zr2,xs2,zs2,0.02*zmax)

#					  Draw Wavefronts
	  call vpcolor(6)
	  do iarc = 1, 2*narcs {
	    call vpupline(xval(1,iarc),zval(1,iarc),nangles)
	  }

	}
#
#					option=2 ==> reflector kinematics
	if (option == 2) {		
          call vpcolor(5)
          call vpfat(plotfat)
          call vputext(xs,surface-slop,8,0,'S')
          call vputext(xc,surface-slop,8,0,'C')
          call vputext(xr,zr+3.0*slop,8,0,'R')
	  x=0.5*(xr+y)
	  z=0.5*(zr+surface)
          call vputext(x-slop,z,8,0,'d')
	  call vpdash(.1,.1,.1,.1)	# dashed vertical line
	  call vpumove(xc,zc)
	  call vpudraw(xr,zr)
	  x=xc 
	  z=0.5*(zc+zr)
          call vputext(x-slop,z,8,0,'z')
	}
#					option=3 ==> Tuchel's law
	if (option == 3) {		
          call vpcolor(5)
          call vpfat(plotfat)
          call vputext(xs, zs -slop,8,0,'S')
          call vputext(xs1,zs1-slop,8,0,'S\F15 \v131 \-')
          call vputext(xr,zr+3.0*slop,8,0,'R')
          call vputext(xr1,zr1+3.0*slop,8,0,'R\F15 \v131 \-')
	  call vputext(xp+1.0*slop,zp+1.0*slop,8,0,'P')
	  x=0.5*(xr+y)
	  z=0.5*(zr+surface)
          call vputext(x-slop,z,8,0,'d')
#					  second shotpoint
          call vpcolor(4)
 	  call vpuarrow(xs1,zs1,xr1,zr1,0.02*zmax)
 	  call vpuarrow(xr1,zr1,xs1,zs1,0.02*zmax)

	  call vpdash(.1,.1,.1,.1)	# dashed wavefront line
          call vpcolor(6)
 	  call vpumove(xs,zs)
	  call vpudraw(xp,zp)
	}



# draw a frame
	if(wantframe != 0)
	{
	   call vpdash(0.,0.,0.,0.)
	   call vpcolor(7)
	   call vpfat(1)
 	   call vpumove(xmin,zmin)
 	   call vpudraw(xmin,zmax)
 	   call vpudraw(xmax,zmax)
 	   call vpudraw(xmax,zmin)
 	   call vpudraw(xmin,zmin)
	}
stop
end
