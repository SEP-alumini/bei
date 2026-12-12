
module fdmig
  use tridiag

  implicit none
  real, parameter, private :: sixth = 0.122996

contains

  subroutine wavemovie (nw, nlam, dx,dz,v, p)
    integer,                 intent (in)  :: nw, nlam
    real,                    intent (in)  :: dx, dz, v
    real, dimension (:,:,:), intent (out) :: p

    integer                               :: iw, ix, iz, it, nx, nz, nt
    real                                  :: w, wov, x0, z0, lambda, dw, dt, x, phase, pi2
    complex, dimension (size (p, 2))      :: q, cd
    complex                               :: aa, a, b, c, cshift, a1, b1, a2, b2, endl, endr

    nz = size (p, 1) ; nx = size (p, 2) ; nt = size (p, 3)
    pi2 = 2.*acos(-1.)
    lambda=nz*dz/nlam; dw=v*pi2/lambda;  dt=pi2/(nt*dw)
    x0 = nx*dx/3; z0 = nz*dz/2
    p = 0.

    call ctris_init (nx)
    do iw = 1,nw 				  ! superimpose nw frequencies
       w =  iw*dw; wov = w/v			  ! frequency / velocity
       x0 = nx*dx/3; z0 = nz*dz/2
       do ix = 1,nx 				  ! initial conditions for a
          x = ix*dx-x0;			          ! collapsing spherical wave
          phase = wov*sqrt(z0**2+x**2)
          q(ix) = cexp(cmplx(0.,phase))
       end do
       aa = (0.,1.)*dz/(4.*dx**2*wov) 		  ! tridiagonal matrix coefficients
 
       a =sixth-aa
       c =sixth-aa 
       b = 1. + 2.*aa - 2*sixth

       do iz = 1,nz 				  ! extrapolation in depth
          ! diffraction term
          cd(2:nx-1) = (sixth+aa)*q(3:)   +(1.-2.*aa-2.*sixth)*q(2:nx-1)+(sixth+aa)*q(:nx-2)
          cd(1)      = (sixth+aa)*q(2)    +(1.-2.*aa-2.*sixth)*q(1)     +(sixth+aa)*q(1)
          cd(nx)     = (sixth+aa)*q(nx-1) +(1.-2.*aa-2.*sixth)*q(nx)    +(sixth+aa)*q(nx)
		
          a1=2.*q(2)*conjg(q(3))
          b1= q(2)*conjg(q(2))+q(3)*conjg(q(3)) 
          if(b1==cmplx(0.,0.)) then
             a1=cmplx(0.,0.)	
          else
             a1=a1/b1
          end if
          if(aimag(a1)<0.) a1=conjg(a1)
	
          a2=2.*q(nx-1)*conjg(q(nx-2))
          b2= q(nx-1)*conjg(q(nx-1))+q(nx-2)*conjg(q(nx-2)) 
          if(b2==(0.,0.)) then
             a2=(0.,0.)
          else
             a2=a2/b2
          end if
          if(aimag(a2)<0.) a2=conjg(a2)
          a2=1.    !zero slope at right-side
          endl=c*a1+b        
          endr=a*a2+b       
          call ctris (endl,a,b,c,endr,cd,q) ! Solves complex tridiagonal equations
          q = q * cexp(cmplx(0.,wov*dz))          ! shifting term
          do it=1,nt 			          ! evolution in time
             cshift = cexp(cmplx(0.,-w*it*dt))
             p(iz,:,it) = p(iz,:,it)+q*cshift
          end do
       end do
    end do
    call ctris_close ()

  end subroutine wavemovie

end module fdmig
