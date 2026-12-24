import re,glob
W="https://en.wikipedia.org/wiki/"
plate=("Kirchhoff–Love plate theory","Kirchhoff%E2%80%93Love_plate_theory")
def m(pref):
    return pref
rules=[("circular_offcentre",("Fourier series","Fourier_series")),("circular",plate),("annular",plate),("navier",("Navier solution for plates","Bending_of_plates")),("levy",("Lévy solution for plates","Bending_of_plates")),
("sphere_pressure_batch",("SIMD","Single_instruction,_multiple_data")),("cylinder_pressure_batch",("SIMD","Single_instruction,_multiple_data")),
("cylinder_edge",("thin shell","Thin-shell_structure")),("series_sum_aitken",("Aitken's delta-squared process","Aitken%27s_delta-squared_process")),("series_sum_st",("convergent series","Convergent_series")),
("dome",("membrane stress","Membrane_stress")),("roof",("membrane stress","Membrane_stress")),("pressure",("membrane stress","Membrane_stress")),("new",("flexural rigidity","Flexural_rigidity"))]
n=0
for f in glob.glob("src/*.rs"):
    if f.endswith(("batch.rs","error.rs","lib.rs","float.rs")) and "batch.rs" not in f: continue
    lines=open(f).read().split("\n"); out=[]
    for i,l in enumerate(lines):
        mm=re.match(r'\s*pub fn (\w+)',l)
        if mm and "fn_done" and i>0:
            name=mm.group(1)
            for k,v in rules:
                if k in name:
                    # find end of doc block
                    j=len(out)-1
                    while j>=0 and out[j].lstrip().startswith("#["): j-=1
                    if j>=0 and out[j].startswith("///") and "wikipedia" not in "".join(out[max(0,j-30):j+1]):
                        out.insert(j+1,f"/// Background: [{v[0]}]({W}{v[1]}).")
                        out.insert(j+1,"///"); n+=1
                    break
        out.append(l)
    open(f,"w").write("\n".join(out))
print(n)
