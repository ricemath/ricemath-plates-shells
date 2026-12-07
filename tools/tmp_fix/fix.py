import re
p = 'docs/sverif/report.md'
L = open(p).read().split('\n')
del L[10]
for i, x in enumerate(L):
    if x.startswith('| D5.'):
        L[i] = x.replace('F4', 'F9')
open(p, 'w').write('\n'.join(L))
p = 'docs/sverif/followups.md'
s = open(p).read()
s = re.sub(r'<<<<<<< HEAD\n(.*?)=======\n(.*?)>>>>>>> [0-9a-f]+\n',
           lambda m: m.group(1).replace('F4 remains', 'F9 remains') + '\n' + m.group(2), s, flags=re.S)
open(p, 'w').write(s)
