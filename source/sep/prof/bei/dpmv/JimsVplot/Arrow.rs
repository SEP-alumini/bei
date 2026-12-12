#	Generate a vplot file that draws arrows if input is a complex
#	array; sized polygons if input is a real array.
#
#	Arrow < file.h out=file.v 
#
# FILES:
#	INPUT:	
#		stdin:	data file
#	OUTPUT:
#		stdout:	vplot file
#		
# PARAMETERS:
#	FROM INPUT:
#		n1,n2:		coordinates of the slowness models
#		d1,o1:
#		d2,o2:
#	FROM PAR:
#		corner=20:	number of corners of polygon
#		esize=4		=4, real; =8, complex
#		xll,yll,xur,yur the true coordinates of the vplot
#		plotcol=6 	color of plot
#		plotfat=1	fat of plot
#		pad=1		=0 no pad; =1 pad
#		polarity=1	1 or -1
#		wantframe=1	=0 no frame; =1 frame
#		lsize=1.	
#
# NOTE:
#% end of self doc
#
#-------------
# keyword: arrow, polygon
#-------------

integer nz,nx,corner

from history:	integer n1:nz,n2:nx,corner=20

allocate:	real rr(nz,nx),xx(corner+1),yy(corner+1)
allocate:	complex cc(nz,nx)

subroutine submain(nz,nx,corner,rr,cc,xx,yy)

integer nz,nx,n3
integer iz,ix,i3
integer esize,corner,icorner
integer plotcol,plotfat,polarity,pad
integer wantframe
integer infd,outfd, input,output
real z0,x0,dz,dx
real xll,yll,xur,yur
real xmin,ymin,xmax,ymax
real xcenter,ycenter
real x1,y1,x2,y2,lsize
real rrmin,rrmax,absmax,theta,theta0,dtheta
real rr(nz,nx),xx(corner+1),yy(corner+1)
complex cc(nz,nx)
character*50 out

# PARAMETERS
#    INPUT 
	from history:	integer esize=4,n3=1
	from history:	real o1:z0=0.,o2:x0=0.,d1:dz=0.01,d2:dx=0.01
	from par:	integer corner=20
	from par:	integer plotcol=6,plotfat=1,polarity=1,pad=1
	from par:	integer wantframe=1
	from par:	real xll=1.705,yll=1.37,xur=11.945,yur=8.87
	from par:	real lsize=1.

#    OUTPUT
	to history:	integer n1:nz,n2:nx
	to history:	real o1:z0,d1:dz,o2:x0,d2:dx
	to history:	real lsize

# CHECK
	if(esize != 4 & esize != 8)
	   call erexit('esize must be 4 or 8')

# FILES
#   INPUT
	infd = input()

#   OUTPUT
	outfd = output()
	if(getch('out','s',out) == 0)
	   call vpfilep(outfd)
	else
	   call vpfile(out)

	call vperase()

	call hclose()

# CALCULATION 
	#set parameters
	xmin = x0-pad*dx
	ymin = z0-pad*dz
	xmax = x0+(nx-1)*dx+pad*dx
	ymax = z0+(nz-1)*dz+pad*dz
	xcenter=0.5*(xmin+xmax)
	ycenter=0.5*(ymin+ymax)
	lsize = lsize*min(dx,dz)
	theta0 = 0.
	dtheta = 8.*atan(1.)/corner

	# set vplot scales
	call vporig(xll,yur)
	call vpuorig(xmin,ymin)
        x1 = (xur-xll)/(xmax-xmin)
        y1 = -(yur-yll)/(ymax-ymin)
	call vpscale(x1,y1)

	do i3 = 1,n3
	{
	   write(0,*) 'frame',i3
# read input data
	   if(esize == 4)
	      call reed(infd,rr,4*nz*nx)
	   else if(esize == 8)
	      call reed(infd,cc,8*nz*nx)

# normalize data
	   if(esize == 4)
	   {
	      rrmin = rr(1,1)
	      rrmax = rr(1,1)
	      do ix = 1,nx
	         do iz = 1,nz
	         {
	            rrmin = min(rrmin,rr(iz,ix))
	            rrmax = max(rrmax,rr(iz,ix))
	         }
	      absmax = max(abs(rrmin),abs(rrmax))
	      if(absmax == 0.)
	         call erexit('data are all zeros')
	      do ix = 1,nx
	         do iz = 1,nz
	            if(rrmin > 0 & rrmin != rrmax) 
	               rr(iz,ix) = (rr(iz,ix)-rrmin)/(absmax-rrmin)
	            else if(rrmax < 0 & rrmin != rrmax)
	               rr(iz,ix) = (rr(iz,ix)-rrmax)/(absmax-rrmax)
	            else
	               rr(iz,ix) = rr(iz,ix)/absmax
	      do ix = 1,nx
	         do iz = 1,nz
	               rr(iz,ix) = polarity*rr(iz,ix)
	   }
	   else if(esize == 8)
	      do ix = 1,nx
	         do iz = 1,nz
	            cc(iz,ix) = polarity*cc(iz,ix)/(abs(cc(iz,ix))+1.e-12)

# draw arrows or polygons
	   call vpcolor(plotcol)
	   call vpfat(plotfat)
	   do ix = 1,nx
	   {
	      x1 = x0+(ix-1)*dx
	      do iz = 1,nz
	      {
	         y1 = z0+(iz-1)*dz
	         if(esize == 4)
	         {
	            do icorner = 1,corner
	            {
	                theta = theta0+(icorner-1)*dtheta
	                xx(icorner) = x1+0.5*lsize*rr(iz,ix)*sin(theta)
	                yy(icorner) = y1+0.5*lsize*rr(iz,ix)*cos(theta)
	            }
	            xx(corner+1) = xx(1)
	            yy(corner+1) = yy(1)
	            if(rr(iz,ix) <= 0.)
	               call vpufill(xx,yy,corner+1)
	            else
	               call vpupline(xx,yy,corner+1)
	         }
	         else if(esize == 8)
	         {
	            x2 = x1+lsize*real(cc(iz,ix))
	            y2 = y1+lsize*aimag(cc(iz,ix))
	            call vpuarrow(x1,y1,x2,y2,0.2*lsize)
	         }
	      }
           } # end loop over shots
   
# draw a window
	   if(wantframe != 0.)
	   {
	      call vpcolor(7)
	      call vpfat(1)
	      call vpumove(xmin,ymin)
	      call vpudraw(xmin,ymax)
	      call vpudraw(xmax,ymax)
	      call vpudraw(xmax,ymin)
	      call vpudraw(xmin,ymin)
	   }
	}
	   
stop
end
