#!/usr/bin/env python3
import sys, json, time, base64, subprocess, os

def ensure_curl_cffi():
    candidates = [None]
    for base in ['/tmp/pylibs', os.path.join(os.path.expanduser('~'), 'curl_cffi_lib')]:
        if os.path.isdir(base):
            candidates.append(base)
    for base in candidates:
        if base:
            sys.path.insert(0, base)
        try:
            from curl_cffi import requests as creq
            return creq
        except ImportError:
            if base:
                sys.path.pop(0)
    print("curl_cffi is missing and is being installed now", file=sys.stderr, flush=True)
    subprocess.check_call([sys.executable, "-m", "pip", "install", "--quiet", "curl_cffi"])
    from curl_cffi import requests as creq
    return creq

creq = ensure_curl_cffi()

def solve_pow(d, diff):
    import hashlib
    full = diff // 2; nib = diff % 2; t = 0
    while True:
        h = hashlib.sha256((d + str(t)).encode()).digest()
        if all(b == 0 for b in h[:full]) and (not nib or h[full] >> 4 == 0):
            return t, h.hex()
        t += 1

def solve_altcha(chal):
    import hashlib
    p = chal['parameters']; n = 0
    while True:
        h = hashlib.pbkdf2_hmac('sha256', (p['salt'] + str(n)).encode(), p['nonce'].encode(), p['cost'], dklen=p['keyLength'])
        if h.hex().startswith(p['keyPrefix']):
            break
        n += 1
    sol = {
        'algorithm': p['algorithm'],
        'challenge': base64.b64encode(json.dumps(p, separators=(',', ':')).encode()).decode(),
        'number': n, 'salt': p['salt'], 'signature': chal['signature'],
    }
    return base64.b64encode(json.dumps(sol, separators=(',', ':')).encode()).decode()

def main():
    session = None
    for raw in sys.stdin:
        raw = raw.strip()
        if not raw:
            continue
        try:
            req = json.loads(raw)
        except Exception:
            print(json.dumps({'ok': False, 'error': 'invalid json'}), flush=True)
            continue
        op = req.get('op')
        try:
            if op == 'new':
                session = creq.Session(impersonate='chrome')
                px = req.get('proxy')
                if px:
                    session.proxies = {'http': px, 'https': px}
                out = {'ok': True}
            elif op == 'get':
                r = session.get(req['url'], timeout=req.get('timeout', 60),
                                allow_redirects=req.get('follow', True),
                                headers=req.get('headers', {}))
                out = {'ok': True, 'status': r.status_code, 'url': str(r.url),
                       'headers': dict(r.headers), 'body': r.text}
            elif op == 'post':
                r = session.post(req['url'], data=req.get('data'), json=req.get('json'),
                                 timeout=req.get('timeout', 60), allow_redirects=False,
                                 headers=req.get('headers', {}))
                out = {'ok': True, 'status': r.status_code, 'url': str(r.url),
                       'headers': dict(r.headers), 'body': r.text}
            elif op == 'pow':
                t, h = solve_pow(req['data'], req['difficulty'])
                out = {'ok': True, 'nonce': t, 'digest': h}
            elif op == 'altcha':
                out = {'ok': True, 'solution': solve_altcha(req['challenge'])}
            elif op == 'cookies':
                out = {'ok': True, 'cookies': session.cookies.get_dict()}
            elif op == 'exit':
                print(json.dumps({'ok': True}), flush=True)
                break
            else:
                out = {'ok': False, 'error': 'unknown op'}
        except Exception as exc:
            out = {'ok': False, 'error': str(exc)}
        print(json.dumps(out), flush=True)

if __name__ == '__main__':
    main()
