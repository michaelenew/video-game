import re
S='./'
rows=[l.split() for l in open(S+'mounds.txt')]
ms=[(round(float(a)*100),round(float(b)*100),round(float(c)*100),round(float(d)*100)) for a,b,c,d in rows]
ms=[m for m in ms if m[3]>=10]
out="pub const CROSSING: [(i32, i32, i32, i32); %d] = [\n"%len(ms)
line="   "
for m in ms:
    t=" (%d, %d, %d, %d),"%m
    if len(line)+len(t)>96: out+=line+"\n"; line="   "
    line+=t
out+=line+"\n];\n"
p='crates/sim/src/underfall/layout.rs'
s=open(p).read()
a=s.index("pub const CROSSING"); b=s.index("];\n",a)+3
s=s[:a]+out+s[b:]
lines=open(S+'lines.rs.txt').read()
a=s.index("/// **The main way**"); b=s.index("/// **The builder's hill**")
s=s[:a]+lines+"\n"+s[b:]
open(p,'w').write(s)
print(len(ms))
