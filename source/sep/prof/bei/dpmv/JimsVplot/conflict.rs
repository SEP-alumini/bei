#	Generate a vplot file that draws arrows if input is a complex
#	array; sized polygons if input is a real array.
#
#	conflict.x par=parafile.p out=file.v 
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
#		pad=1		=0 no pad; =1 pad
#		polarity=1	1 or -1
#		wantframe=1	=0 no frame; =1 frame
#		theta=45.	angle of dipping fault plane
#		y=0.5		midpoint position
#		h0=0.0		minimum half-offset
#		hmax=1.0	maximum half-offset
#		animate=0	=1 animate over h; =0 do not animate
#
# NOTE:
#% end of self doc
#
#-------------
# keyword: dmo geometry
#-------------

integer narray

from par:	integer narray=20

allocate:	real xx(narray),zz(narray)

subroutine submain(narray,xx,zz)

integer narray,nh,ih
integer plotcol,plotfat,polarity,pad,fat
integer wantframe,animate, thetsv
integer outfd, output
real xll,yll,xur,yur
real xmin,zmin,xmax,zmax
real xcenter,zcenter,xscale,zscale
real x,z,xp,zp,z1,z2,z3
real theta,y,h0,dh,tanth
real h,hmax,d,xd,xi,mu,xr,zr,sinth,costh
real xx(narray),zz(narray)
character*50 out

# PARAMETERS
#    INPUT 
	from par:	integer nh=20
	from par:	integer plotcol=6,plotfat=1,polarity=1,pad=1
	from par:	integer wantframe=1,animate=0
	from par:	real xll=1.705,yll=1.37,xur=11.945,yur=8.87
	from par:	real theta=45.,y=0.5,h0=0.0,hmax=1.0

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
 	dh = (hmax - h0)/(nh-1)
	thetsv = theta
	theta = theta*4.*atan(1.)/180.
	z1 = 2.
	z2 = 1.5
	z3 = 2.8
	tanth = tan(theta)
	sinth = sin(theta)
	costh = cos(theta)
	xmin = min(-2.,-z1*tanth-0.1*z3)
	zmin = 0.
	xmax = max(2.,y+hmax+0.1*z3)
	zmax = 3.
	xcenter=0.5*(xmin+xmax)
	zcenter=0.5*(zmin+zmax)

	# set vplot scales
	call vporig(xll,yur)
	call vpuorig(xmin,zmin)
        xscale = (xur-xll)/(xmax-xmin)
        zscale = -(yur-yll)/(zmax-zmin)
	call vpscale(xscale,zscale)

# flat reflectors
	do ih = 1,nh
	{
	h = h0+(ih-1)*dh
	if( y-h <= -z1*tanth ) continue
	call vpcolor(plotcol)
	call vpfat(plotfat)
# flat reflector to left of fault
	x = xmin
	z = z2
	call vpumove(x,z)
	x = -(z1-z2)*tan(theta)
	z = z2
	call vpudraw(x,z)
# flat reflector to right of fault
	x = 0.
	z = z1
	call vpumove(x,z)
	x = xmax
	z = z1
	call vpudraw(x,z)
# fault
	x = -z1*tan(theta)
	z = 0.
	call vpumove(x,z)
	x = (z3-z1)*tan(theta)
	z = z3
	call vpudraw(x,z)
# ray path of flat reflector to right of fault
	call vpcolor(2)
	x = y-h
	z = zmin
	xp = y-0.5*h
	zp = 0.5*(z1+zmin)
	call vpuarrow(x,z,xp,zp,0.02*z3)
	x = y
	z = z1
	call vpudraw(x,z)
	xp = y+0.5*h
	zp = 0.5*(z1+zmin)
	call vpuarrow(x,z,xp,zp,0.02*z3)
	x = y+h
	z = zmin
	call vpudraw(x,z)

# ray path of fault 
	d = costh*(y+z1*tanth)
	xd = h/d*costh*(d-h*sinth)
	xi = sinth*(y-h+z1*tanth)
	mu = xi+xd
	xr = -z1*tanth+sinth*mu
	zr = costh*mu
	call vpcolor(4)
# shot to reflection point
	x = y-h
	z = zmin
	xp = 0.5*(y-h+xr)
	zp = 0.5*(zr+zmin)
	call vpuarrow(x,z,xp,zp,0.02*z3)
	x = xr
	z = zr
	call vpudraw(x,z)
# reflection point to receiver
	xp = 0.5*(y+h+xr)
	zp = 0.5*(zr+zmin)
	call vpuarrow(x,z,xp,zp,0.02*z3)
	x = y+h
	z = zmin
	call vpudraw(x,z)
	call vpcolor(4)
# annotate Delta L
	if(ih == nh) {
	  xp = xr + 0.5 * h*h/d*sinth*costh*costh
	  zp = zr + 0.5 * h*h/d*sinth*costh*sinth
          call vputext(xp,zp,8,-thetsv,'\\F9 D \\F3 L')
	}

# normal ray from fault
#	call vpdash(0.2,0.1,0.2,0.1)
#	x = xr
#	z = zr
#	call vpumove(x,z)
#	x = -z1*tanth+mu/sinth
#	z = zmin
#	call vpudraw(x,z)
#	call vpdash(0.,0.,0.,0.)
	
# surface
	call vpcolor(7)
	fat = 2*plotfat
	call vpfat(fat)
	x = xmin
	z = zmin
	call vpumove(x,z)
	x = xmax
	z = zmin
	call vpudraw(x,z)
# text
 	if(animate == 1 || ih == nh ) {
          call vpcolor(5)
          call vpfat(plotfat)
          call vptjust(4,6)
          x = y
          z = zmin-0.04*z3
          call vputext(x,z,8,0,'M')
          x = y-h
          z = zmin-0.04*z3
          call vputext(x,z,8,0,'S')
          x = y+h
          z = zmin-0.04*z3
          call vputext(x,z,8,0,'G')
 	}

 	if(ih != nh && animate == 1)
	   call vperase()

	}					# End of loop over offsets

# draw a frame
	if(wantframe != 0.)
	{
	   call vpcolor(7)
	   call vpfat(1)
#	   call vpumove(xmin,zmin)
#	   call vpudraw(xmin,zmax)
#	   call vpudraw(xmax,zmax)
#	   call vpudraw(xmax,zmin)
#	   call vpudraw(xmin,zmin)
	}
	   
stop
end
