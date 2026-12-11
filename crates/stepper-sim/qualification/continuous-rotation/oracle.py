import argparse

import numpy as np
from scipy.integrate import solve_ivp

parser = argparse.ArgumentParser(description="Compare both Rust traces with an independent DOP853 solution.")
parser.add_argument("baseline")
parser.add_argument("candidate")
args = parser.parse_args()
base = np.loadtxt(args.baseline, delimiter=",")
candidate = np.loadtxt(args.candidate, delimiter=",")
assert np.array_equal(base[:, :2], candidate[:, :2])
R, L, K, P, D, J, B, T, C, RTH, ALPHA, G = 4.1/1.5, .003, .18, 50, .01, 5e-6, .0001, 25, 25, 8, .00393, .003
VA, VB = 4.1/8, -4.1/16

def derived(theta, w, ia, ib, temp):
    sin, cos = np.sin(P*theta), np.cos(P*theta)
    tem = K*(-ia*sin+ib*cos)
    eg, ed = -G*np.sin(theta), -D*np.sin(4*P*theta)
    energy = .5*J*w*w + .5*L*(ia*ia+ib*ib) + G*(1-np.cos(theta)) + D/(4*P)*(1-np.cos(4*P*theta)) + C*(temp-T)
    return tem, -K*w*sin, K*w*cos, eg, ed, energy

def rhs(t, state, sign):
    theta, w, ia, ib, temp = state
    tem, ea, eb, tg, td, _ = derived(*state)
    rt = R*(1+ALPHA*(temp-T))
    return w, (tem+tg+td+sign*.04-B*w)/J, (VA-rt*ia-ea)/L, (VB-rt*ib-eb)/L, (rt*(ia*ia+ib*ib)-(temp-T)/RTH)/C

def matrix(rows):
    _, _, *extra = derived(*rows[:, 2:7].T)
    return np.column_stack((rows[:,2:11], np.full(len(rows), VB), *extra[1:]))

errors = np.zeros((2, 13))
for sign in [1, -1]:
    a = base[base[:,0]==sign]
    b = candidate[candidate[:,0]==sign]
    times = a[:,1]
    sol = solve_ivp(rhs, (0, times[-1]), (sign*3.1, 0, 0, 0, 25), args=(sign,), t_eval=times, method='DOP853', max_step=0.00025, rtol=2e-13, atol=1e-14)
    assert sol.success
    ref = np.column_stack((*sol.y, *derived(*sol.y)[:3], np.full(len(times), VA), np.full(len(times), VB), *derived(*sol.y)[3:]))
    errors[0] = np.maximum(errors[0], np.max(np.abs(matrix(a)-matrix(b)), axis=0))
    errors[1] = np.maximum(errors[1], np.max(np.abs(matrix(b)-ref), axis=0))
    print('sign/range', sign, b[:,2].min(),b[:,2].max())
for n, e, f in zip(['angle_rad','omega_rad_s','ia_A','ib_A','temperature_C','T_em_Nm','emf_a_V','emf_b_V','va_V','vb_V','T_gravity_Nm','T_detent_Nm','stored_J'], *errors):
    print(f'{n:18} {e:.3e} {f:.3e}')
assert (errors[1] < (1e-6, 1e-4, 1e-5, 1e-5, 1e-6, 1e-5, 1e-4, 1e-4, 1e-12, 1e-12, 1e-6, 1e-5, 1e-5)).all()
