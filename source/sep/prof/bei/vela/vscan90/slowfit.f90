module slowfit

implicit none
integer,                          private :: nt, nv
real,                             private :: v0, range, dv
real, dimension (:), allocatable, private :: s   

contains

  subroutine slowfit_init (ns, vsurface, alpha, t0, dt, s0, ds, slow)
    integer,             intent (in)  :: ns 
    real,                intent (in)  :: vsurface, alpha, t0, dt, s0, ds
    real, dimension (:), intent (out) :: slow

    integer                      :: it, is
    real                         :: t
    nt=size(slow) ; v0 = vsurface; range = 5.*ds
    do it =1, nt ; t = alpha*(t0 + dt*it) 
       slow (it) = 1./(vsurface * sqrt((exp(t) - 1.)/t))
    end do
    nv = ns; dv = ds ; allocate (s (ns))
    s = (/ (s0 + ds*(is-1), is=1,ns) /)
  end subroutine slowfit_init

  subroutine slowfit_apply (scan,slow)
    real, dimension (:,:), pointer :: scan
    real, dimension (:)            :: slow

    integer                        :: it, irange
    real                           :: num, den
    real, dimension (:),   pointer :: scant

    do irange= nv/4, 5, -1                            ! shrink the fairway
       do it=    1, nt
          scant => scan(it,:)
          where ((s > 1./1.6)        .or. &           ! water
          (s > slow(it) + irange*dv) .or. &
          (s < slow(it) - irange*dv)) scant = 0.
          num = sum (scant * s)
          if (num == 0.) then
             slow (it) = 1./v0
          else
             den = sum (scant)
             slow(it) = num / (den + epsilon (den))
          end if
       end do
    end do
  end subroutine slowfit_apply

  subroutine slowfit_close ()
    deallocate (s)
  end subroutine slowfit_close

end module slowfit
