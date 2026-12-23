module ricemath_chemprops
  use, intrinsic :: iso_c_binding
  use ricemath_chemprops_c
  implicit none
  private
  public :: rm_record, error_kind, error_kind_name, error_position, version
  integer(c_int32_t), parameter, public :: RM_OK = 0, RM_INVALID_INPUT = 1, RM_NO_VALUE = 2
  integer(c_int32_t), parameter, public :: RM_NULL_POINTER = 3, RM_PANIC = 4, RM_UNKNOWN_ERROR = 5
  type :: rm_record
    integer(c_int32_t) :: present = 0
    integer(c_int32_t) :: form = 0
    integer(c_int64_t) :: count = 0
    real(c_double) :: tmin = 0
    real(c_double) :: tmax = 0
    real(c_double) :: coefficients(8) = 0
  end type rm_record
  public :: is_inchikey, is_inchikey_f32, cg_tc, cg_tc_f32
  public :: cg_pc, cg_pc_f32, cg_vc, cg_vc_f32
  public :: cg_tb, cg_tb_f32, cg_tm, cg_tm_f32
  public :: cg_omega, cg_omega_f32, rackett_volume, rackett_volume_f32
  public :: rackett_volume_ref, rackett_volume_ref_f32, costald_volume, costald_volume_f32
  public :: dippr_100, dippr_100_f32, dippr_101, dippr_101_f32
  public :: dippr_102, dippr_102_f32, dippr_104, dippr_104_f32
  public :: dippr_105, dippr_105_f32, dippr_106, dippr_106_f32
  public :: dippr_107, dippr_107_f32, group_sum, group_sum_f32
  public :: joback_tb, joback_tb_f32, joback_tm, joback_tm_f32
  public :: joback_tc, joback_tc_f32, joback_pc, joback_pc_f32
  public :: joback_vc, joback_vc_f32, joback_hf, joback_hf_f32
  public :: joback_gf, joback_gf_f32, joback_hvap, joback_hvap_f32
  public :: joback_hfus, joback_hfus_f32, joback_cp, joback_cp_f32
  public :: joback_viscosity, joback_viscosity_f32, lydersen_tc, lydersen_tc_f32
  public :: lydersen_pc, lydersen_pc_f32, lydersen_vc, lydersen_vc_f32
  public :: nasa7_cp_r, nasa7_cp_r_f32, nasa7_h_rt, nasa7_h_rt_f32
  public :: nasa7_s_r, nasa7_s_r_f32, nasa9_cp_r, nasa9_cp_r_f32
  public :: nasa9_h_rt, nasa9_h_rt_f32, nasa9_s_r, nasa9_s_r_f32
  public :: shomate_cp, shomate_cp_f32, shomate_enthalpy, shomate_enthalpy_f32
  public :: shomate_entropy, shomate_entropy_f32, letsou_stiel_viscosity, letsou_stiel_viscosity_f32
  public :: chapman_enskog_viscosity, chapman_enskog_viscosity_f32, sato_riedel_conductivity, sato_riedel_conductivity_f32
  public :: eucken_conductivity, eucken_conductivity_f32, eucken_modified_conductivity, eucken_modified_conductivity_f32
  public :: antoine_pressure, antoine_pressure_f32, antoine_temperature, antoine_temperature_f32
  public :: wagner_pressure, wagner_pressure_f32, wagner36_pressure, wagner36_pressure_f32
  public :: lee_kesler_pressure, lee_kesler_pressure_f32, ambrose_walton_pressure, ambrose_walton_pressure_f32
  public :: acentric_factor, acentric_factor_f32, lee_kesler_acentric, lee_kesler_acentric_f32
  public :: watson_enthalpy, watson_enthalpy_f32, pitzer_enthalpy, pitzer_enthalpy_f32
  public :: riedel_enthalpy, riedel_enthalpy_f32, chen_enthalpy, chen_enthalpy_f32
  public :: parse_record, parse_record_f32, record_eval, record_eval_f32
  public :: wagner_temperature, wagner_temperature_f32
  public :: wagner36_temperature, wagner36_temperature_f32
  public :: dippr_100_temperature, dippr_100_temperature_f32
  public :: dippr_101_temperature, dippr_101_temperature_f32
  public :: dippr_102_temperature, dippr_102_temperature_f32
  public :: dippr_104_temperature, dippr_104_temperature_f32
  public :: dippr_105_temperature, dippr_105_temperature_f32
  public :: dippr_106_temperature, dippr_106_temperature_f32
  public :: dippr_107_temperature, dippr_107_temperature_f32
  public :: kay_tc, kay_tc_f32
  public :: kay_pc, kay_pc_f32
  public :: kay_omega, kay_omega_f32
  public :: lorentz_sigma, lorentz_sigma_f32
  public :: berthelot_epsilon, berthelot_epsilon_f32
contains
  function error_kind(code) result(r)
    integer(c_int32_t), intent(in) :: code
    integer(c_int32_t) :: r
    r = rm_chemprops_error_kind(code)
  end function
  function error_position(code) result(r)
    integer(c_int32_t), intent(in) :: code
    integer(c_int32_t) :: r
    r = code / 256 - 1
  end function
  function c_text(p) result(s)
    type(c_ptr), intent(in) :: p
    character(len=:), allocatable :: s
    character(kind=c_char), pointer :: a(:)
    integer :: i, n
    if (.not. c_associated(p)) then
      s = ''
      return
    end if
    call c_f_pointer(p, a, [256])
    n = 0
    do i = 1, 256
      if (a(i) == c_null_char) exit
      n = i
    end do
    allocate (character(len=n) :: s)
    do i = 1, n
      s(i:i) = a(i)
    end do
  end function
  function error_kind_name(code) result(s)
    integer(c_int32_t), intent(in) :: code
    character(len=:), allocatable :: s
    s = c_text(rm_chemprops_error_kind_name(code))
  end function
  function version() result(s)
    character(len=:), allocatable :: s
    s = c_text(rm_chemprops_version())
  end function
  subroutine fill_field(d, field)
    type(rm_detail_c), intent(in) :: d
    character(len=*), intent(inout), optional :: field
    integer :: i
    if (.not. present(field)) return
    field = ''
    do i = 1, min(32, len(field))
      if (d%field(i) == c_null_char) exit
      field(i:i) = d%field(i)
    end do
  end subroutine
  subroutine is_inchikey(key, out, status, field)
    character(len=*), intent(in) :: key
    integer(c_int32_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_is_inchikey(key, int(len(key), c_size_t), out, d)
    call fill_field(d, field)
  end subroutine
  subroutine is_inchikey_f32(key, out, status, field)
    character(len=*), intent(in) :: key
    integer(c_int32_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_is_inchikey_f32(key, int(len(key), c_size_t), out, d)
    call fill_field(d, field)
  end subroutine
  subroutine cg_tc(sum, out, status, field)
    real(c_double), intent(in) :: sum
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_cg_tc(sum, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine cg_tc_f32(sum, out, status, field)
    real(c_float), intent(in) :: sum
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_cg_tc_f32(sum, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine cg_pc(sum, out, status, field)
    real(c_double), intent(in) :: sum
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_cg_pc(sum, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine cg_pc_f32(sum, out, status, field)
    real(c_float), intent(in) :: sum
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_cg_pc_f32(sum, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine cg_vc(sum, out, status, field)
    real(c_double), intent(in) :: sum
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_cg_vc(sum, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine cg_vc_f32(sum, out, status, field)
    real(c_float), intent(in) :: sum
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_cg_vc_f32(sum, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine cg_tb(sum, out, status, field)
    real(c_double), intent(in) :: sum
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_cg_tb(sum, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine cg_tb_f32(sum, out, status, field)
    real(c_float), intent(in) :: sum
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_cg_tb_f32(sum, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine cg_tm(sum, out, status, field)
    real(c_double), intent(in) :: sum
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_cg_tm(sum, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine cg_tm_f32(sum, out, status, field)
    real(c_float), intent(in) :: sum
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_cg_tm_f32(sum, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine cg_omega(sum, out, status, field)
    real(c_double), intent(in) :: sum
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_cg_omega(sum, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine cg_omega_f32(sum, out, status, field)
    real(c_float), intent(in) :: sum
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_cg_omega_f32(sum, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine rackett_volume(tc, pc, zra, t, out, status, field)
    real(c_double), intent(in) :: tc
    real(c_double), intent(in) :: pc
    real(c_double), intent(in) :: zra
    real(c_double), intent(in) :: t
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_rackett_volume(tc, pc, zra, t, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine rackett_volume_f32(tc, pc, zra, t, out, status, field)
    real(c_float), intent(in) :: tc
    real(c_float), intent(in) :: pc
    real(c_float), intent(in) :: zra
    real(c_float), intent(in) :: t
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_rackett_volume_f32(tc, pc, zra, t, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine rackett_volume_ref(tc, zra, t_ref, v_ref, t, out, status, field)
    real(c_double), intent(in) :: tc
    real(c_double), intent(in) :: zra
    real(c_double), intent(in) :: t_ref
    real(c_double), intent(in) :: v_ref
    real(c_double), intent(in) :: t
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_rackett_volume_ref(tc, zra, t_ref, v_ref, t, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine rackett_volume_ref_f32(tc, zra, t_ref, v_ref, t, out, status, field)
    real(c_float), intent(in) :: tc
    real(c_float), intent(in) :: zra
    real(c_float), intent(in) :: t_ref
    real(c_float), intent(in) :: v_ref
    real(c_float), intent(in) :: t
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_rackett_volume_ref_f32(tc, zra, t_ref, v_ref, t, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine costald_volume(tc, v_star, omega, t, out, status, field)
    real(c_double), intent(in) :: tc
    real(c_double), intent(in) :: v_star
    real(c_double), intent(in) :: omega
    real(c_double), intent(in) :: t
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_costald_volume(tc, v_star, omega, t, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine costald_volume_f32(tc, v_star, omega, t, out, status, field)
    real(c_float), intent(in) :: tc
    real(c_float), intent(in) :: v_star
    real(c_float), intent(in) :: omega
    real(c_float), intent(in) :: t
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_costald_volume_f32(tc, v_star, omega, t, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine dippr_100(c, t, out, status, field)
    real(c_double), intent(in) :: c(:)
    real(c_double), intent(in) :: t
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    if (size(c) < 5) then
      status = 257
      if (present(field)) field = 'c'
      return
    end if
    status = rm_chemprops_dippr_100(c, t, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine dippr_100_f32(c, t, out, status, field)
    real(c_float), intent(in) :: c(:)
    real(c_float), intent(in) :: t
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    if (size(c) < 5) then
      status = 257
      if (present(field)) field = 'c'
      return
    end if
    status = rm_chemprops_dippr_100_f32(c, t, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine dippr_101(c, t, out, status, field)
    real(c_double), intent(in) :: c(:)
    real(c_double), intent(in) :: t
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    if (size(c) < 5) then
      status = 257
      if (present(field)) field = 'c'
      return
    end if
    status = rm_chemprops_dippr_101(c, t, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine dippr_101_f32(c, t, out, status, field)
    real(c_float), intent(in) :: c(:)
    real(c_float), intent(in) :: t
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    if (size(c) < 5) then
      status = 257
      if (present(field)) field = 'c'
      return
    end if
    status = rm_chemprops_dippr_101_f32(c, t, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine dippr_102(c, t, out, status, field)
    real(c_double), intent(in) :: c(:)
    real(c_double), intent(in) :: t
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    if (size(c) < 4) then
      status = 257
      if (present(field)) field = 'c'
      return
    end if
    status = rm_chemprops_dippr_102(c, t, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine dippr_102_f32(c, t, out, status, field)
    real(c_float), intent(in) :: c(:)
    real(c_float), intent(in) :: t
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    if (size(c) < 4) then
      status = 257
      if (present(field)) field = 'c'
      return
    end if
    status = rm_chemprops_dippr_102_f32(c, t, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine dippr_104(c, t, out, status, field)
    real(c_double), intent(in) :: c(:)
    real(c_double), intent(in) :: t
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    if (size(c) < 5) then
      status = 257
      if (present(field)) field = 'c'
      return
    end if
    status = rm_chemprops_dippr_104(c, t, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine dippr_104_f32(c, t, out, status, field)
    real(c_float), intent(in) :: c(:)
    real(c_float), intent(in) :: t
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    if (size(c) < 5) then
      status = 257
      if (present(field)) field = 'c'
      return
    end if
    status = rm_chemprops_dippr_104_f32(c, t, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine dippr_105(c, t, out, status, field)
    real(c_double), intent(in) :: c(:)
    real(c_double), intent(in) :: t
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    if (size(c) < 4) then
      status = 257
      if (present(field)) field = 'c'
      return
    end if
    status = rm_chemprops_dippr_105(c, t, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine dippr_105_f32(c, t, out, status, field)
    real(c_float), intent(in) :: c(:)
    real(c_float), intent(in) :: t
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    if (size(c) < 4) then
      status = 257
      if (present(field)) field = 'c'
      return
    end if
    status = rm_chemprops_dippr_105_f32(c, t, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine dippr_106(c, tc, t, out, status, field)
    real(c_double), intent(in) :: c(:)
    real(c_double), intent(in) :: tc
    real(c_double), intent(in) :: t
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    if (size(c) < 5) then
      status = 257
      if (present(field)) field = 'c'
      return
    end if
    status = rm_chemprops_dippr_106(c, tc, t, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine dippr_106_f32(c, tc, t, out, status, field)
    real(c_float), intent(in) :: c(:)
    real(c_float), intent(in) :: tc
    real(c_float), intent(in) :: t
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    if (size(c) < 5) then
      status = 257
      if (present(field)) field = 'c'
      return
    end if
    status = rm_chemprops_dippr_106_f32(c, tc, t, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine dippr_107(c, t, out, status, field)
    real(c_double), intent(in) :: c(:)
    real(c_double), intent(in) :: t
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    if (size(c) < 5) then
      status = 257
      if (present(field)) field = 'c'
      return
    end if
    status = rm_chemprops_dippr_107(c, t, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine dippr_107_f32(c, t, out, status, field)
    real(c_float), intent(in) :: c(:)
    real(c_float), intent(in) :: t
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    if (size(c) < 5) then
      status = 257
      if (present(field)) field = 'c'
      return
    end if
    status = rm_chemprops_dippr_107_f32(c, t, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine group_sum(counts, values, out, status, field)
    real(c_double), intent(in) :: counts(:), values(:)
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_group_sum(counts, int(size(counts), c_size_t), values, int(size(values), c_size_t), out, d)
    call fill_field(d, field)
  end subroutine
  subroutine group_sum_f32(counts, values, out, status, field)
    real(c_float), intent(in) :: counts(:), values(:)
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_group_sum_f32(counts, int(size(counts), c_size_t), values, int(size(values), c_size_t), out, d)
    call fill_field(d, field)
  end subroutine
  subroutine joback_tb(sum, out, status, field)
    real(c_double), intent(in) :: sum
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_joback_tb(sum, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine joback_tb_f32(sum, out, status, field)
    real(c_float), intent(in) :: sum
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_joback_tb_f32(sum, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine joback_tm(sum, out, status, field)
    real(c_double), intent(in) :: sum
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_joback_tm(sum, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine joback_tm_f32(sum, out, status, field)
    real(c_float), intent(in) :: sum
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_joback_tm_f32(sum, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine joback_tc(tb, sum, out, status, field)
    real(c_double), intent(in) :: tb
    real(c_double), intent(in) :: sum
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_joback_tc(tb, sum, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine joback_tc_f32(tb, sum, out, status, field)
    real(c_float), intent(in) :: tb
    real(c_float), intent(in) :: sum
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_joback_tc_f32(tb, sum, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine joback_pc(atoms, sum, out, status, field)
    real(c_double), intent(in) :: atoms
    real(c_double), intent(in) :: sum
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_joback_pc(atoms, sum, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine joback_pc_f32(atoms, sum, out, status, field)
    real(c_float), intent(in) :: atoms
    real(c_float), intent(in) :: sum
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_joback_pc_f32(atoms, sum, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine joback_vc(sum, out, status, field)
    real(c_double), intent(in) :: sum
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_joback_vc(sum, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine joback_vc_f32(sum, out, status, field)
    real(c_float), intent(in) :: sum
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_joback_vc_f32(sum, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine joback_hf(sum, out, status, field)
    real(c_double), intent(in) :: sum
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_joback_hf(sum, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine joback_hf_f32(sum, out, status, field)
    real(c_float), intent(in) :: sum
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_joback_hf_f32(sum, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine joback_gf(sum, out, status, field)
    real(c_double), intent(in) :: sum
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_joback_gf(sum, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine joback_gf_f32(sum, out, status, field)
    real(c_float), intent(in) :: sum
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_joback_gf_f32(sum, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine joback_hvap(sum, out, status, field)
    real(c_double), intent(in) :: sum
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_joback_hvap(sum, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine joback_hvap_f32(sum, out, status, field)
    real(c_float), intent(in) :: sum
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_joback_hvap_f32(sum, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine joback_hfus(sum, out, status, field)
    real(c_double), intent(in) :: sum
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_joback_hfus(sum, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine joback_hfus_f32(sum, out, status, field)
    real(c_float), intent(in) :: sum
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_joback_hfus_f32(sum, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine joback_cp(sums, t, out, status, field)
    real(c_double), intent(in) :: sums(:)
    real(c_double), intent(in) :: t
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    if (size(sums) < 4) then
      status = 257
      if (present(field)) field = 'sums'
      return
    end if
    status = rm_chemprops_joback_cp(sums, t, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine joback_cp_f32(sums, t, out, status, field)
    real(c_float), intent(in) :: sums(:)
    real(c_float), intent(in) :: t
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    if (size(sums) < 4) then
      status = 257
      if (present(field)) field = 'sums'
      return
    end if
    status = rm_chemprops_joback_cp_f32(sums, t, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine joback_viscosity(mw, sums, t, out, status, field)
    real(c_double), intent(in) :: mw
    real(c_double), intent(in) :: sums(:)
    real(c_double), intent(in) :: t
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    if (size(sums) < 2) then
      status = 513
      if (present(field)) field = 'sums'
      return
    end if
    status = rm_chemprops_joback_viscosity(mw, sums, t, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine joback_viscosity_f32(mw, sums, t, out, status, field)
    real(c_float), intent(in) :: mw
    real(c_float), intent(in) :: sums(:)
    real(c_float), intent(in) :: t
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    if (size(sums) < 2) then
      status = 513
      if (present(field)) field = 'sums'
      return
    end if
    status = rm_chemprops_joback_viscosity_f32(mw, sums, t, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine lydersen_tc(tb, sum, out, status, field)
    real(c_double), intent(in) :: tb
    real(c_double), intent(in) :: sum
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_lydersen_tc(tb, sum, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine lydersen_tc_f32(tb, sum, out, status, field)
    real(c_float), intent(in) :: tb
    real(c_float), intent(in) :: sum
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_lydersen_tc_f32(tb, sum, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine lydersen_pc(mw, sum, out, status, field)
    real(c_double), intent(in) :: mw
    real(c_double), intent(in) :: sum
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_lydersen_pc(mw, sum, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine lydersen_pc_f32(mw, sum, out, status, field)
    real(c_float), intent(in) :: mw
    real(c_float), intent(in) :: sum
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_lydersen_pc_f32(mw, sum, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine lydersen_vc(sum, out, status, field)
    real(c_double), intent(in) :: sum
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_lydersen_vc(sum, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine lydersen_vc_f32(sum, out, status, field)
    real(c_float), intent(in) :: sum
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_lydersen_vc_f32(sum, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine nasa7_cp_r(a, t, out, status, field)
    real(c_double), intent(in) :: a(:)
    real(c_double), intent(in) :: t
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    if (size(a) < 7) then
      status = 257
      if (present(field)) field = 'a'
      return
    end if
    status = rm_chemprops_nasa7_cp_r(a, t, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine nasa7_cp_r_f32(a, t, out, status, field)
    real(c_float), intent(in) :: a(:)
    real(c_float), intent(in) :: t
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    if (size(a) < 7) then
      status = 257
      if (present(field)) field = 'a'
      return
    end if
    status = rm_chemprops_nasa7_cp_r_f32(a, t, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine nasa7_h_rt(a, t, out, status, field)
    real(c_double), intent(in) :: a(:)
    real(c_double), intent(in) :: t
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    if (size(a) < 7) then
      status = 257
      if (present(field)) field = 'a'
      return
    end if
    status = rm_chemprops_nasa7_h_rt(a, t, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine nasa7_h_rt_f32(a, t, out, status, field)
    real(c_float), intent(in) :: a(:)
    real(c_float), intent(in) :: t
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    if (size(a) < 7) then
      status = 257
      if (present(field)) field = 'a'
      return
    end if
    status = rm_chemprops_nasa7_h_rt_f32(a, t, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine nasa7_s_r(a, t, out, status, field)
    real(c_double), intent(in) :: a(:)
    real(c_double), intent(in) :: t
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    if (size(a) < 7) then
      status = 257
      if (present(field)) field = 'a'
      return
    end if
    status = rm_chemprops_nasa7_s_r(a, t, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine nasa7_s_r_f32(a, t, out, status, field)
    real(c_float), intent(in) :: a(:)
    real(c_float), intent(in) :: t
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    if (size(a) < 7) then
      status = 257
      if (present(field)) field = 'a'
      return
    end if
    status = rm_chemprops_nasa7_s_r_f32(a, t, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine nasa9_cp_r(a, t, out, status, field)
    real(c_double), intent(in) :: a(:)
    real(c_double), intent(in) :: t
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    if (size(a) < 9) then
      status = 257
      if (present(field)) field = 'a'
      return
    end if
    status = rm_chemprops_nasa9_cp_r(a, t, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine nasa9_cp_r_f32(a, t, out, status, field)
    real(c_float), intent(in) :: a(:)
    real(c_float), intent(in) :: t
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    if (size(a) < 9) then
      status = 257
      if (present(field)) field = 'a'
      return
    end if
    status = rm_chemprops_nasa9_cp_r_f32(a, t, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine nasa9_h_rt(a, t, out, status, field)
    real(c_double), intent(in) :: a(:)
    real(c_double), intent(in) :: t
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    if (size(a) < 9) then
      status = 257
      if (present(field)) field = 'a'
      return
    end if
    status = rm_chemprops_nasa9_h_rt(a, t, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine nasa9_h_rt_f32(a, t, out, status, field)
    real(c_float), intent(in) :: a(:)
    real(c_float), intent(in) :: t
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    if (size(a) < 9) then
      status = 257
      if (present(field)) field = 'a'
      return
    end if
    status = rm_chemprops_nasa9_h_rt_f32(a, t, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine nasa9_s_r(a, t, out, status, field)
    real(c_double), intent(in) :: a(:)
    real(c_double), intent(in) :: t
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    if (size(a) < 9) then
      status = 257
      if (present(field)) field = 'a'
      return
    end if
    status = rm_chemprops_nasa9_s_r(a, t, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine nasa9_s_r_f32(a, t, out, status, field)
    real(c_float), intent(in) :: a(:)
    real(c_float), intent(in) :: t
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    if (size(a) < 9) then
      status = 257
      if (present(field)) field = 'a'
      return
    end if
    status = rm_chemprops_nasa9_s_r_f32(a, t, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine shomate_cp(c, t, out, status, field)
    real(c_double), intent(in) :: c(:)
    real(c_double), intent(in) :: t
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    if (size(c) < 8) then
      status = 257
      if (present(field)) field = 'c'
      return
    end if
    status = rm_chemprops_shomate_cp(c, t, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine shomate_cp_f32(c, t, out, status, field)
    real(c_float), intent(in) :: c(:)
    real(c_float), intent(in) :: t
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    if (size(c) < 8) then
      status = 257
      if (present(field)) field = 'c'
      return
    end if
    status = rm_chemprops_shomate_cp_f32(c, t, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine shomate_enthalpy(c, t, out, status, field)
    real(c_double), intent(in) :: c(:)
    real(c_double), intent(in) :: t
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    if (size(c) < 8) then
      status = 257
      if (present(field)) field = 'c'
      return
    end if
    status = rm_chemprops_shomate_enthalpy(c, t, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine shomate_enthalpy_f32(c, t, out, status, field)
    real(c_float), intent(in) :: c(:)
    real(c_float), intent(in) :: t
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    if (size(c) < 8) then
      status = 257
      if (present(field)) field = 'c'
      return
    end if
    status = rm_chemprops_shomate_enthalpy_f32(c, t, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine shomate_entropy(c, t, out, status, field)
    real(c_double), intent(in) :: c(:)
    real(c_double), intent(in) :: t
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    if (size(c) < 8) then
      status = 257
      if (present(field)) field = 'c'
      return
    end if
    status = rm_chemprops_shomate_entropy(c, t, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine shomate_entropy_f32(c, t, out, status, field)
    real(c_float), intent(in) :: c(:)
    real(c_float), intent(in) :: t
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    if (size(c) < 8) then
      status = 257
      if (present(field)) field = 'c'
      return
    end if
    status = rm_chemprops_shomate_entropy_f32(c, t, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine letsou_stiel_viscosity(tc, pc, omega, mw, t, out, status, field)
    real(c_double), intent(in) :: tc
    real(c_double), intent(in) :: pc
    real(c_double), intent(in) :: omega
    real(c_double), intent(in) :: mw
    real(c_double), intent(in) :: t
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_letsou_stiel_viscosity(tc, pc, omega, mw, t, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine letsou_stiel_viscosity_f32(tc, pc, omega, mw, t, out, status, field)
    real(c_float), intent(in) :: tc
    real(c_float), intent(in) :: pc
    real(c_float), intent(in) :: omega
    real(c_float), intent(in) :: mw
    real(c_float), intent(in) :: t
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_letsou_stiel_viscosity_f32(tc, pc, omega, mw, t, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine chapman_enskog_viscosity(mw, sigma, eps_k, t, out, status, field)
    real(c_double), intent(in) :: mw
    real(c_double), intent(in) :: sigma
    real(c_double), intent(in) :: eps_k
    real(c_double), intent(in) :: t
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_chapman_enskog_viscosity(mw, sigma, eps_k, t, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine chapman_enskog_viscosity_f32(mw, sigma, eps_k, t, out, status, field)
    real(c_float), intent(in) :: mw
    real(c_float), intent(in) :: sigma
    real(c_float), intent(in) :: eps_k
    real(c_float), intent(in) :: t
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_chapman_enskog_viscosity_f32(mw, sigma, eps_k, t, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine sato_riedel_conductivity(tc, tb, mw, t, out, status, field)
    real(c_double), intent(in) :: tc
    real(c_double), intent(in) :: tb
    real(c_double), intent(in) :: mw
    real(c_double), intent(in) :: t
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_sato_riedel_conductivity(tc, tb, mw, t, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine sato_riedel_conductivity_f32(tc, tb, mw, t, out, status, field)
    real(c_float), intent(in) :: tc
    real(c_float), intent(in) :: tb
    real(c_float), intent(in) :: mw
    real(c_float), intent(in) :: t
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_sato_riedel_conductivity_f32(tc, tb, mw, t, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine eucken_conductivity(mw, cv, eta, out, status, field)
    real(c_double), intent(in) :: mw
    real(c_double), intent(in) :: cv
    real(c_double), intent(in) :: eta
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_eucken_conductivity(mw, cv, eta, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine eucken_conductivity_f32(mw, cv, eta, out, status, field)
    real(c_float), intent(in) :: mw
    real(c_float), intent(in) :: cv
    real(c_float), intent(in) :: eta
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_eucken_conductivity_f32(mw, cv, eta, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine eucken_modified_conductivity(mw, cv, eta, out, status, field)
    real(c_double), intent(in) :: mw
    real(c_double), intent(in) :: cv
    real(c_double), intent(in) :: eta
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_eucken_modified_conductivity(mw, cv, eta, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine eucken_modified_conductivity_f32(mw, cv, eta, out, status, field)
    real(c_float), intent(in) :: mw
    real(c_float), intent(in) :: cv
    real(c_float), intent(in) :: eta
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_eucken_modified_conductivity_f32(mw, cv, eta, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine antoine_pressure(a, b, c, t, out, status, field)
    real(c_double), intent(in) :: a
    real(c_double), intent(in) :: b
    real(c_double), intent(in) :: c
    real(c_double), intent(in) :: t
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_antoine_pressure(a, b, c, t, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine antoine_pressure_f32(a, b, c, t, out, status, field)
    real(c_float), intent(in) :: a
    real(c_float), intent(in) :: b
    real(c_float), intent(in) :: c
    real(c_float), intent(in) :: t
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_antoine_pressure_f32(a, b, c, t, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine antoine_temperature(a, b, c, p, out, status, field)
    real(c_double), intent(in) :: a
    real(c_double), intent(in) :: b
    real(c_double), intent(in) :: c
    real(c_double), intent(in) :: p
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_antoine_temperature(a, b, c, p, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine antoine_temperature_f32(a, b, c, p, out, status, field)
    real(c_float), intent(in) :: a
    real(c_float), intent(in) :: b
    real(c_float), intent(in) :: c
    real(c_float), intent(in) :: p
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_antoine_temperature_f32(a, b, c, p, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine wagner_pressure(coef, tc, pc, t, out, status, field)
    real(c_double), intent(in) :: coef(:)
    real(c_double), intent(in) :: tc
    real(c_double), intent(in) :: pc
    real(c_double), intent(in) :: t
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    if (size(coef) < 4) then
      status = 257
      if (present(field)) field = 'coef'
      return
    end if
    status = rm_chemprops_wagner_pressure(coef, tc, pc, t, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine wagner_pressure_f32(coef, tc, pc, t, out, status, field)
    real(c_float), intent(in) :: coef(:)
    real(c_float), intent(in) :: tc
    real(c_float), intent(in) :: pc
    real(c_float), intent(in) :: t
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    if (size(coef) < 4) then
      status = 257
      if (present(field)) field = 'coef'
      return
    end if
    status = rm_chemprops_wagner_pressure_f32(coef, tc, pc, t, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine wagner36_pressure(coef, tc, pc, t, out, status, field)
    real(c_double), intent(in) :: coef(:)
    real(c_double), intent(in) :: tc
    real(c_double), intent(in) :: pc
    real(c_double), intent(in) :: t
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    if (size(coef) < 4) then
      status = 257
      if (present(field)) field = 'coef'
      return
    end if
    status = rm_chemprops_wagner36_pressure(coef, tc, pc, t, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine wagner36_pressure_f32(coef, tc, pc, t, out, status, field)
    real(c_float), intent(in) :: coef(:)
    real(c_float), intent(in) :: tc
    real(c_float), intent(in) :: pc
    real(c_float), intent(in) :: t
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    if (size(coef) < 4) then
      status = 257
      if (present(field)) field = 'coef'
      return
    end if
    status = rm_chemprops_wagner36_pressure_f32(coef, tc, pc, t, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine lee_kesler_pressure(tc, pc, omega, t, out, status, field)
    real(c_double), intent(in) :: tc
    real(c_double), intent(in) :: pc
    real(c_double), intent(in) :: omega
    real(c_double), intent(in) :: t
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_lee_kesler_pressure(tc, pc, omega, t, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine lee_kesler_pressure_f32(tc, pc, omega, t, out, status, field)
    real(c_float), intent(in) :: tc
    real(c_float), intent(in) :: pc
    real(c_float), intent(in) :: omega
    real(c_float), intent(in) :: t
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_lee_kesler_pressure_f32(tc, pc, omega, t, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine ambrose_walton_pressure(tc, pc, omega, t, out, status, field)
    real(c_double), intent(in) :: tc
    real(c_double), intent(in) :: pc
    real(c_double), intent(in) :: omega
    real(c_double), intent(in) :: t
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_ambrose_walton_pressure(tc, pc, omega, t, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine ambrose_walton_pressure_f32(tc, pc, omega, t, out, status, field)
    real(c_float), intent(in) :: tc
    real(c_float), intent(in) :: pc
    real(c_float), intent(in) :: omega
    real(c_float), intent(in) :: t
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_ambrose_walton_pressure_f32(tc, pc, omega, t, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine acentric_factor(pc, psat, out, status, field)
    real(c_double), intent(in) :: pc
    real(c_double), intent(in) :: psat
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_acentric_factor(pc, psat, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine acentric_factor_f32(pc, psat, out, status, field)
    real(c_float), intent(in) :: pc
    real(c_float), intent(in) :: psat
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_acentric_factor_f32(pc, psat, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine lee_kesler_acentric(tc, pc, tb, out, status, field)
    real(c_double), intent(in) :: tc
    real(c_double), intent(in) :: pc
    real(c_double), intent(in) :: tb
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_lee_kesler_acentric(tc, pc, tb, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine lee_kesler_acentric_f32(tc, pc, tb, out, status, field)
    real(c_float), intent(in) :: tc
    real(c_float), intent(in) :: pc
    real(c_float), intent(in) :: tb
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_lee_kesler_acentric_f32(tc, pc, tb, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine watson_enthalpy(tc, t_ref, h_ref, n, t, out, status, field)
    real(c_double), intent(in) :: tc
    real(c_double), intent(in) :: t_ref
    real(c_double), intent(in) :: h_ref
    real(c_double), intent(in) :: n
    real(c_double), intent(in) :: t
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_watson_enthalpy(tc, t_ref, h_ref, n, t, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine watson_enthalpy_f32(tc, t_ref, h_ref, n, t, out, status, field)
    real(c_float), intent(in) :: tc
    real(c_float), intent(in) :: t_ref
    real(c_float), intent(in) :: h_ref
    real(c_float), intent(in) :: n
    real(c_float), intent(in) :: t
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_watson_enthalpy_f32(tc, t_ref, h_ref, n, t, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine pitzer_enthalpy(tc, omega, t, out, status, field)
    real(c_double), intent(in) :: tc
    real(c_double), intent(in) :: omega
    real(c_double), intent(in) :: t
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_pitzer_enthalpy(tc, omega, t, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine pitzer_enthalpy_f32(tc, omega, t, out, status, field)
    real(c_float), intent(in) :: tc
    real(c_float), intent(in) :: omega
    real(c_float), intent(in) :: t
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_pitzer_enthalpy_f32(tc, omega, t, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine riedel_enthalpy(tc, pc, tb, out, status, field)
    real(c_double), intent(in) :: tc
    real(c_double), intent(in) :: pc
    real(c_double), intent(in) :: tb
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_riedel_enthalpy(tc, pc, tb, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine riedel_enthalpy_f32(tc, pc, tb, out, status, field)
    real(c_float), intent(in) :: tc
    real(c_float), intent(in) :: pc
    real(c_float), intent(in) :: tb
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_riedel_enthalpy_f32(tc, pc, tb, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine chen_enthalpy(tc, pc, tb, out, status, field)
    real(c_double), intent(in) :: tc
    real(c_double), intent(in) :: pc
    real(c_double), intent(in) :: tb
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_chen_enthalpy(tc, pc, tb, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine chen_enthalpy_f32(tc, pc, tb, out, status, field)
    real(c_float), intent(in) :: tc
    real(c_float), intent(in) :: pc
    real(c_float), intent(in) :: tb
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_chen_enthalpy_f32(tc, pc, tb, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine parse_record(line, out, status, field)
    character(len=*), intent(in) :: line
    type(rm_record), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    type(rm_record_c) :: r
    r = rm_record_c(0, 0, 0_c_int64_t, 0, 0, 0)
    status = rm_chemprops_parse_record(line, int(len(line), c_size_t), r, d)
    out = rm_record(r%present, r%form, r%count, r%tmin, r%tmax, r%coefficients)
    call fill_field(d, field)
  end subroutine
  subroutine parse_record_f32(line, out, status, field)
    character(len=*), intent(in) :: line
    type(rm_record), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    type(rm_record_c) :: r
    r = rm_record_c(0, 0, 0_c_int64_t, 0, 0, 0)
    status = rm_chemprops_parse_record_f32(line, int(len(line), c_size_t), r, d)
    out = rm_record(r%present, r%form, r%count, r%tmin, r%tmax, r%coefficients)
    call fill_field(d, field)
  end subroutine
  subroutine record_eval(record, t, out, status, field)
    type(rm_record), intent(in) :: record
    real(c_double), intent(in) :: t
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    type(rm_record_c) :: r
    out = 0
    r = rm_record_c(record%present, record%form, record%count, record%tmin, record%tmax, record%coefficients)
    status = rm_chemprops_record_eval(r, t, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine record_eval_f32(record, t, out, status, field)
    type(rm_record), intent(in) :: record
    real(c_float), intent(in) :: t
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    type(rm_record_c) :: r
    out = 0
    r = rm_record_c(record%present, record%form, record%count, record%tmin, record%tmax, record%coefficients)
    status = rm_chemprops_record_eval_f32(r, t, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine wagner_temperature(coef, tc, pc, p, t_lo, t_hi, out, status, field)
    real(c_double), intent(in) :: coef(:)
    real(c_double), intent(in) :: tc
    real(c_double), intent(in) :: pc
    real(c_double), intent(in) :: p
    real(c_double), intent(in) :: t_lo
    real(c_double), intent(in) :: t_hi
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    if (size(coef) /= 4) then
      status = 257
      if (present(field)) field = 'coef'
      return
    end if
    status = rm_chemprops_wagner_temperature( &
      coef, tc, pc, p, t_lo, t_hi, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine wagner_temperature_f32(coef, tc, pc, p, t_lo, t_hi, out, status, field)
    real(c_float), intent(in) :: coef(:)
    real(c_float), intent(in) :: tc
    real(c_float), intent(in) :: pc
    real(c_float), intent(in) :: p
    real(c_float), intent(in) :: t_lo
    real(c_float), intent(in) :: t_hi
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    if (size(coef) /= 4) then
      status = 257
      if (present(field)) field = 'coef'
      return
    end if
    status = rm_chemprops_wagner_temperature_f32( &
      coef, tc, pc, p, t_lo, t_hi, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine wagner36_temperature(coef, tc, pc, p, t_lo, t_hi, out, status, field)
    real(c_double), intent(in) :: coef(:)
    real(c_double), intent(in) :: tc
    real(c_double), intent(in) :: pc
    real(c_double), intent(in) :: p
    real(c_double), intent(in) :: t_lo
    real(c_double), intent(in) :: t_hi
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    if (size(coef) /= 4) then
      status = 257
      if (present(field)) field = 'coef'
      return
    end if
    status = rm_chemprops_wagner36_temperature( &
      coef, tc, pc, p, t_lo, t_hi, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine wagner36_temperature_f32(coef, tc, pc, p, t_lo, t_hi, out, status, field)
    real(c_float), intent(in) :: coef(:)
    real(c_float), intent(in) :: tc
    real(c_float), intent(in) :: pc
    real(c_float), intent(in) :: p
    real(c_float), intent(in) :: t_lo
    real(c_float), intent(in) :: t_hi
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    if (size(coef) /= 4) then
      status = 257
      if (present(field)) field = 'coef'
      return
    end if
    status = rm_chemprops_wagner36_temperature_f32( &
      coef, tc, pc, p, t_lo, t_hi, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine dippr_100_temperature(c, y, t_lo, t_hi, out, status, field)
    real(c_double), intent(in) :: c(:)
    real(c_double), intent(in) :: y
    real(c_double), intent(in) :: t_lo
    real(c_double), intent(in) :: t_hi
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    if (size(c) /= 5) then
      status = 257
      if (present(field)) field = 'c'
      return
    end if
    status = rm_chemprops_dippr_100_temperature( &
      c, y, t_lo, t_hi, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine dippr_100_temperature_f32(c, y, t_lo, t_hi, out, status, field)
    real(c_float), intent(in) :: c(:)
    real(c_float), intent(in) :: y
    real(c_float), intent(in) :: t_lo
    real(c_float), intent(in) :: t_hi
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    if (size(c) /= 5) then
      status = 257
      if (present(field)) field = 'c'
      return
    end if
    status = rm_chemprops_dippr_100_temperature_f32( &
      c, y, t_lo, t_hi, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine dippr_101_temperature(c, y, t_lo, t_hi, out, status, field)
    real(c_double), intent(in) :: c(:)
    real(c_double), intent(in) :: y
    real(c_double), intent(in) :: t_lo
    real(c_double), intent(in) :: t_hi
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    if (size(c) /= 5) then
      status = 257
      if (present(field)) field = 'c'
      return
    end if
    status = rm_chemprops_dippr_101_temperature( &
      c, y, t_lo, t_hi, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine dippr_101_temperature_f32(c, y, t_lo, t_hi, out, status, field)
    real(c_float), intent(in) :: c(:)
    real(c_float), intent(in) :: y
    real(c_float), intent(in) :: t_lo
    real(c_float), intent(in) :: t_hi
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    if (size(c) /= 5) then
      status = 257
      if (present(field)) field = 'c'
      return
    end if
    status = rm_chemprops_dippr_101_temperature_f32( &
      c, y, t_lo, t_hi, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine dippr_102_temperature(c, y, t_lo, t_hi, out, status, field)
    real(c_double), intent(in) :: c(:)
    real(c_double), intent(in) :: y
    real(c_double), intent(in) :: t_lo
    real(c_double), intent(in) :: t_hi
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    if (size(c) /= 4) then
      status = 257
      if (present(field)) field = 'c'
      return
    end if
    status = rm_chemprops_dippr_102_temperature( &
      c, y, t_lo, t_hi, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine dippr_102_temperature_f32(c, y, t_lo, t_hi, out, status, field)
    real(c_float), intent(in) :: c(:)
    real(c_float), intent(in) :: y
    real(c_float), intent(in) :: t_lo
    real(c_float), intent(in) :: t_hi
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    if (size(c) /= 4) then
      status = 257
      if (present(field)) field = 'c'
      return
    end if
    status = rm_chemprops_dippr_102_temperature_f32( &
      c, y, t_lo, t_hi, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine dippr_104_temperature(c, y, t_lo, t_hi, out, status, field)
    real(c_double), intent(in) :: c(:)
    real(c_double), intent(in) :: y
    real(c_double), intent(in) :: t_lo
    real(c_double), intent(in) :: t_hi
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    if (size(c) /= 5) then
      status = 257
      if (present(field)) field = 'c'
      return
    end if
    status = rm_chemprops_dippr_104_temperature( &
      c, y, t_lo, t_hi, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine dippr_104_temperature_f32(c, y, t_lo, t_hi, out, status, field)
    real(c_float), intent(in) :: c(:)
    real(c_float), intent(in) :: y
    real(c_float), intent(in) :: t_lo
    real(c_float), intent(in) :: t_hi
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    if (size(c) /= 5) then
      status = 257
      if (present(field)) field = 'c'
      return
    end if
    status = rm_chemprops_dippr_104_temperature_f32( &
      c, y, t_lo, t_hi, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine dippr_105_temperature(c, y, t_lo, t_hi, out, status, field)
    real(c_double), intent(in) :: c(:)
    real(c_double), intent(in) :: y
    real(c_double), intent(in) :: t_lo
    real(c_double), intent(in) :: t_hi
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    if (size(c) /= 4) then
      status = 257
      if (present(field)) field = 'c'
      return
    end if
    status = rm_chemprops_dippr_105_temperature( &
      c, y, t_lo, t_hi, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine dippr_105_temperature_f32(c, y, t_lo, t_hi, out, status, field)
    real(c_float), intent(in) :: c(:)
    real(c_float), intent(in) :: y
    real(c_float), intent(in) :: t_lo
    real(c_float), intent(in) :: t_hi
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    if (size(c) /= 4) then
      status = 257
      if (present(field)) field = 'c'
      return
    end if
    status = rm_chemprops_dippr_105_temperature_f32( &
      c, y, t_lo, t_hi, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine dippr_106_temperature(c, tc, y, t_lo, t_hi, out, status, field)
    real(c_double), intent(in) :: c(:)
    real(c_double), intent(in) :: tc
    real(c_double), intent(in) :: y
    real(c_double), intent(in) :: t_lo
    real(c_double), intent(in) :: t_hi
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    if (size(c) /= 5) then
      status = 257
      if (present(field)) field = 'c'
      return
    end if
    status = rm_chemprops_dippr_106_temperature( &
      c, tc, y, t_lo, t_hi, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine dippr_106_temperature_f32(c, tc, y, t_lo, t_hi, out, status, field)
    real(c_float), intent(in) :: c(:)
    real(c_float), intent(in) :: tc
    real(c_float), intent(in) :: y
    real(c_float), intent(in) :: t_lo
    real(c_float), intent(in) :: t_hi
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    if (size(c) /= 5) then
      status = 257
      if (present(field)) field = 'c'
      return
    end if
    status = rm_chemprops_dippr_106_temperature_f32( &
      c, tc, y, t_lo, t_hi, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine dippr_107_temperature(c, y, t_lo, t_hi, out, status, field)
    real(c_double), intent(in) :: c(:)
    real(c_double), intent(in) :: y
    real(c_double), intent(in) :: t_lo
    real(c_double), intent(in) :: t_hi
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    if (size(c) /= 5) then
      status = 257
      if (present(field)) field = 'c'
      return
    end if
    status = rm_chemprops_dippr_107_temperature( &
      c, y, t_lo, t_hi, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine dippr_107_temperature_f32(c, y, t_lo, t_hi, out, status, field)
    real(c_float), intent(in) :: c(:)
    real(c_float), intent(in) :: y
    real(c_float), intent(in) :: t_lo
    real(c_float), intent(in) :: t_hi
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    if (size(c) /= 5) then
      status = 257
      if (present(field)) field = 'c'
      return
    end if
    status = rm_chemprops_dippr_107_temperature_f32( &
      c, y, t_lo, t_hi, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine kay_tc(x, tc, out, status, field)
    real(c_double), intent(in) :: x(:)
    real(c_double), intent(in) :: tc(:)
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_kay_tc( &
      x, size(x, kind=c_size_t), tc, size(tc, kind=c_size_t), out, d)
    call fill_field(d, field)
  end subroutine
  subroutine kay_tc_f32(x, tc, out, status, field)
    real(c_float), intent(in) :: x(:)
    real(c_float), intent(in) :: tc(:)
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_kay_tc_f32( &
      x, size(x, kind=c_size_t), tc, size(tc, kind=c_size_t), out, d)
    call fill_field(d, field)
  end subroutine
  subroutine kay_pc(x, pc, out, status, field)
    real(c_double), intent(in) :: x(:)
    real(c_double), intent(in) :: pc(:)
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_kay_pc( &
      x, size(x, kind=c_size_t), pc, size(pc, kind=c_size_t), out, d)
    call fill_field(d, field)
  end subroutine
  subroutine kay_pc_f32(x, pc, out, status, field)
    real(c_float), intent(in) :: x(:)
    real(c_float), intent(in) :: pc(:)
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_kay_pc_f32( &
      x, size(x, kind=c_size_t), pc, size(pc, kind=c_size_t), out, d)
    call fill_field(d, field)
  end subroutine
  subroutine kay_omega(x, omega, out, status, field)
    real(c_double), intent(in) :: x(:)
    real(c_double), intent(in) :: omega(:)
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_kay_omega( &
      x, size(x, kind=c_size_t), omega, size(omega, kind=c_size_t), out, d)
    call fill_field(d, field)
  end subroutine
  subroutine kay_omega_f32(x, omega, out, status, field)
    real(c_float), intent(in) :: x(:)
    real(c_float), intent(in) :: omega(:)
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_kay_omega_f32( &
      x, size(x, kind=c_size_t), omega, size(omega, kind=c_size_t), out, d)
    call fill_field(d, field)
  end subroutine
  subroutine lorentz_sigma(sigma_i, sigma_j, out, status, field)
    real(c_double), intent(in) :: sigma_i
    real(c_double), intent(in) :: sigma_j
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_lorentz_sigma( &
      sigma_i, sigma_j, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine lorentz_sigma_f32(sigma_i, sigma_j, out, status, field)
    real(c_float), intent(in) :: sigma_i
    real(c_float), intent(in) :: sigma_j
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_lorentz_sigma_f32( &
      sigma_i, sigma_j, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine berthelot_epsilon(eps_i, eps_j, k_ij, out, status, field)
    real(c_double), intent(in) :: eps_i
    real(c_double), intent(in) :: eps_j
    real(c_double), intent(in) :: k_ij
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_berthelot_epsilon( &
      eps_i, eps_j, k_ij, out, d)
    call fill_field(d, field)
  end subroutine
  subroutine berthelot_epsilon_f32(eps_i, eps_j, k_ij, out, status, field)
    real(c_float), intent(in) :: eps_i
    real(c_float), intent(in) :: eps_j
    real(c_float), intent(in) :: k_ij
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    character(len=*), intent(inout), optional :: field
    type(rm_detail_c) :: d
    out = 0
    status = rm_chemprops_berthelot_epsilon_f32( &
      eps_i, eps_j, k_ij, out, d)
    call fill_field(d, field)
  end subroutine
end module ricemath_chemprops
