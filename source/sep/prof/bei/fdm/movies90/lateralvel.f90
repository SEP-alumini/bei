module fdmig
  use tridiag

  implicit none

contains

  subroutine wavemovie (nw, nlam, dx,dz,v, p)
    integer,                 intent (in)  :: nw, nlam
    real,                    intent (in)  :: dx, dz, v
    real, dimension (:,:,:), intent (out) :: p

    integer                               :: iw, ix, iz, it, nx, nz, nt
    real                                  :: w, wov, sine, lambda, dw, dt, x, phase, pi2, slow, x0, z0, ds
    complex, dimension (size (p, 2))      :: q, cd
    complex                               :: aa, a, b, c, cshift


    nz = size (p, 1) ; nx = size (p, 2) ; nt = size (p, 3)
    pi2 = 2.*acos(-1.)
    lambda=nz*dz/nlam; dw=v*pi2/lambda;  dt=pi2/(nt*dw)
    x0 = nx*dx/3; z0 = nz*dz/2
    p = 0.; sine = sin(0.*pi2/360.)

    call ctris_init (nx)
    do iw = 1,nw 				  ! superimpose nw frequencies
       w =  iw*dw; wov = w/v			  ! frequency / velocity
       do ix = 1,nx 				  ! initial conditions for a
          x = ix*dx			          ! collapsing spherical wave
          phase = wov*sine*x
          q(ix) = cexp(cmplx(0.,phase))
       end do
       aa = (0.,1.)*dz/(4.*dx**2*wov) 		  ! tridiagonal matrix coefficients

       a = -aa
       c = -aa 
       b = 1. + 2.*aa 

       do iz = 1,nz 				  ! extrapolation in depth
          ! diffraction term
          cd(2:nx-1) = aa*q(3:)+(1.-2.*aa)*q(2:nx-1)+aa*q(:nx-2)
          cd(1) = 0.;      cd(nx) = 0.
          call ctris(-a,a,b,c,-c,cd,q)            ! Solves complex tridiagonal equations
          do ix = 1, nx
             slow = 4./6.*(ix-1)/(nx-1)/v+1./v
             ds = slow*w
             cshift = cexp(cmplx(0.,ds*dz))
             q (ix) = q (ix) * cshift                       ! shifting term
          end do
          do it=1,nt 			          ! evolution in time
             cshift = cexp(cmplx(0.,-w*it*dt))
             p(iz,:,it) = p(iz,:,it)+q*cshift
          end do
       end do
    end do
    call ctris_close ()

  end subroutine wavemovie

end module fdmig
