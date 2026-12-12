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
    complex                               :: aa, bb, a, b, c, cshift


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
          phase = -wov*sqrt(z0**2+x**2)
          q(ix) = cexp(cmplx(0.,phase))
       end do
       aa = (0.,1.)*dz/(4.*dx**2*wov) 		  ! tridiagonal matrix coefficients
       bb=1/(2.*wov*dx)**2			  ! add the third derivative term

       a =sixth+bb-aa
       c =sixth+bb-aa 
       b = 1. + 2.*aa - bb*2. - 2*sixth

       do iz = 1,nz 				  ! extrapolation in depth
          ! diffraction term
          cd(2:nx-1) = (sixth+bb+aa)*q(3:)+(1.-2.*aa-2.*bb-2*sixth)*q(2:nx-1)+(sixth+bb+aa)*q(:nx-2)
          cd(1) = 0.;      cd(nx) = 0.
          call ctris(-a,a,b,c,-c,cd,q)            ! Solves complex tridiagonal equations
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
