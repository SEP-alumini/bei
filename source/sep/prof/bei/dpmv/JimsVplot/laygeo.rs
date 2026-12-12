#	Purpose:Draws raypath geometry for a dipping
#		reflector at finite offset
#	Author: Jim Black
#
#	laygeo.x par=parafile.p out=file.v 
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
#		basic=1         =1 simpler diagram; =0 more complicated
#
# NOTE:
#% end of self doc
#
#-------------
# keyword: dmo geometry
#-------------

subroutine submain()

integer plotcol,plotfat,fat
integer wantframe,basic
integer outfd, output
real xll,yll,xur,yur
real xmin,zmin,xmax,zmax,slop
real xcenter,zcenter,xscale,zscale
real x,z,x1,z1,xs,xg,xr,zr,xrp,zrp,y,h,surface,d
real xsp,zsp,xx,zx,xb,zb,xa,za,xstart,zstart,xend,zend,xz,xp,zp
real theta,tanth,sinth,costh
character*50 out

# PARAMETERS
#    INPUT 
	from par:	integer plotcol=6,plotfat=1
	from par:	integer wantframe=0,basic=1
	from par:	real xll=1.705,yll=1.37,xur=11.945,yur=8.87
	from par:	real d=1.4,theta=30.,h=1.0,y=0.5

#    OUTPUT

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
#					Origin is at midpoint
	theta = theta*4.*atan(1.)/180.
	tanth = tan(theta)
	sinth = sin(theta)
	costh = cos(theta)
	xs = y - h
	xg = y + h
	xrp = y - d*sinth 
	xr  = y - d*sinth - h*h*costh*costh*sinth/d
	zrp = surface + d*costh 
	zr  = surface + d*costh - h*h*costh*sinth*sinth/d
	xsp = y - h   - 2*(d-h*sinth)*sinth
	zsp = surface + 2*(d-h*sinth)*costh
	xx  = y + h   - 2*h*costh*costh
	zx  = surface - 2*h*sinth*costh
	xb  = y       - h*costh*costh
	zb  = surface - h*sinth*costh
	xa  = xs -      (d-h*sinth)*sinth
	za  = surface + (d-h*sinth)*costh
	xz  = y - h*h/d*sinth
	xp  = xz +      h*h/d*sinth*costh*costh
	zp  = surface + h*h/d*sinth*costh*sinth

	xstart = xsp
	zstart = surface + d/costh + tanth * (xstart-y)
	xend = 0.5*(xg + y)
	zend = surface + d/costh + tanth * (xend-y)

	slop = 0.05*d
	xmin = -2.
	zmin = -1.
	xmax =  2.
	zmax = 2.
	xcenter=0.5*(xmin+xmax)
	zcenter=0.5*(zmin+zmax)

	# set vplot scales
	call vporig(xll,yur)
	call vpuorig(xmin,zmin)
        xscale = (xur-xll)/(xmax-xmin)
        zscale = -(yur-yll)/(zmax-zmin)
	call vpscale(xscale,zscale)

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

# 					dipping reflector
	call vpcolor(2)
	x=xstart
	z=zstart
	call vpumove(x,z)
	x=xend
	z=zend
	call vpudraw(x,z)
	call vpdash(0.,0.,0.,0.)
#					indicate angle theta
	call vpcolor(7)
	call vpdash(.1,.1,.1,.1)
	x=xend
	z=zend
	call vpumove(x,z)
	x=xend-0.5*h
	z=zend
	call vpudraw(x,z)
	call vpdash(.0,.0,.0,.0)

# 					finite-offset raypaths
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
	x1 = xg
	z1 = surface
 	call vpuarrow(x,z,x1,z1,0.02*zmax)
	
# 					text
        call vpcolor(5)
        call vpfat(plotfat)
        call vptjust(4,6)
        call vputext(xs-0.5*slop,surface-slop,8,0,'S')
        call vputext(xg,surface-slop,8,0,'G')
        call vputext(y,surface-slop,8,0,'M')
        call vputext(xr,zr+2.0*slop,8,0,'R')
        call vputext(xrp+0.5*slop,zrp+slop,8,0,'R\\F15 \\v131 \\-')
	x=0.5*(xrp+y)
	z=0.5*(zrp+surface)
        call vputext(x-slop,z,8,0,'d')
#					theta
	call vputext(xend-4*slop,  zend-slop,8,0,'\\F9 q')

	if (basic != 1) {
	  call vputext(xg-4*slop, surface-slop,8,0,'\\F9 q')
          call vputext(xsp-0.5*slop,zsp,8,0,'S\\F15 \\v131 \\-')
          call vputext(xx,zx-slop,8,0,'X')
          call vputext(xb-slop,zb,8,0,'B')
          call vputext(xa-0.5*slop,za-1.5*slop,8,0,'A')
	}
	if (basic == 1) {
          call vputext(xz,surface-slop,8,0,'Z')
          call vputext(xp+slop,zp,8,0,'P')
	}

	call vpfat(plotfat)
#					S' to G
	call vpcolor(4)
	x = xsp
	z = zsp
 	x1 = xr
 	z1 = zr
	if (basic != 1)
 	  call vpuarrow(x,z,x1,z1,0.02*zmax)

#					draw dashed lines
	call vpdash(.1,.1,.1,.1)

#					S' to X to G
	call vpcolor(6)
	x=xsp
	z=zsp
	call vpumove(x,z)
	x=xx
	z=zx
	if (basic != 1) call vpudraw(x,z)
	x=xg
	z=surface
	if (basic != 1) call vpudraw(x,z)

#					R' to M to B
	x=xrp
	z=zrp
	call vpumove(x,z)
	x=y
	z=surface
	call vpudraw(x,z)
	x=xb
	z=zb
	if (basic != 1) call vpudraw(x,z)

#					R to Z and Z to P (basic=1 only)
	call vpdash(0.,0.,0.,0.)
	x=xr
	z=zr
	call vpumove(x,z)
	x=xz
	z=surface
	if (basic == 1) call vpudraw(x,z)
	x=xp
	z=zp
	call vpdash(.1,.1,.1,.1)
	if (basic == 1) call vpudraw(x,z)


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
