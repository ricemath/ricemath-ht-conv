import re,sys
fm=open('docs/pages/functions.md').read()
names="kuehn_goldstein_horizontal_cylinder_nusselt mixed_convection_nusselt popiel_churchill_vertical_cylinder_nusselt richardson_number".split()
for f in sys.argv[1:]:
    t=open(f).read()
    for n in names:
        p=re.search(r"(?m)^### "+n+r"\n\n\*\*In plain words:\*\*[ \t]*(.*?)(?=\n\s*\n)",fm,re.S)[1]
        p=" ".join(p.split())
        t,c=re.subn(r"(?m)(^### `"+n+r"`\n\n- \*\*In plain words:\*\* )(.*?)(?=\n\s*\n)",lambda m:m[1]+p,t,flags=re.S)
        print(f,n,c)
    open(f,'w').write(t)
