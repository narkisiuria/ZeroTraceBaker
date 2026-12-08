import socket
import sys

lhost = "0.0.0.0"
lport = 9999
timeout = 30

def main(lhost=lhost, lport=lport, timeout=timeout):
    with socket.socket(socket.AF_INET, socket.SOCK_STREAM) as s:
        s.bind((lhost, lport))
        s.settimeout(timeout)
        print("[+] server is up")
        print("[*] waiting for incoming connections...")
        s.listen()
        
        (conn, addr) = s.accept()
        
        with conn:
            raw_in = conn.recv(8194)
            pretty_in = raw_in.decode('utf-8').strip()
            
            if "200" in pretty_in:
                print("success!")
                print("tool ran with no errors.")
                sys.exit(0)
            
            else:
                print(f"tool ran with error/s: {pretty_in}")
                sys.exit(1)
                
if __name__ == "__main__":
    main()