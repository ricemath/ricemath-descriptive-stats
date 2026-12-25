import re
names = ["chi_square_gof","chi_square_gof_uniform","chi_square_independence","g_test_gof","g_test_independence","expected_counts","cramers_v","phi_coefficient","mcnemar","p_adjust","reject"]
fn = open("docs/pages/functions.md", encoding="utf-8").read()
perl = open("docs/perl.md", encoding="utf-8").read()
def sec(n):
    m = re.search(r"^### `?%s`?\n(.*?)(?=^#{1,3} |\Z)" % n, fn, re.M | re.S)
    return m[1]
def field(body, f):
    m = re.search(r"\*\*%s:\*\*[ \t]*\n?(.*?)(?=\n\*\*|\Z)" % re.escape(f), body, re.S)
    return m[1].strip() if m else ""
out = []
for n in names:
    b = sec(n)
    call = "`use Math::RiceMath::Stats qw(%s);` then call `%s` with the inputs below. For single precision, call `%s_f32` with the same arguments." % (n, n, n)
    parts = ["### `%s`" % n, "", "**In plain words:** " + field(b, "In plain words"), "",
             "**Call:** " + call, "",
             "**Inputs:**", "", field(b, "Inputs"), "",
             "**Result:** Perl returns " + ("a hash reference with the keys `statistic`, `df`, `p_value` and `min_expected`." if n.startswith(("chi","g_test")) else "the value that the Rust function returns: ") + "" if False else "**Result:** " + field(b, "Result") + " Tables are array references of row array references; a result list is an array reference; a record is a hash reference.", "",
             "**It fails when:** " + field(b, "It fails when") + " Perl throws a `Math::RiceMath::Stats::Error::InvalidInput` object; a method name that p_adjust or reject does not know is a plain `croak` text.", "",
             "**Method:** " + field(b, "Method"), ""]
    out.append("\n".join(parts))
new = "\n".join(out)
m = re.search(r"^Not in this language: (.+)$", perl, re.M)
rest = [x for x in m[1].split(", ") if x not in names]
perl = perl[:m.start()] + "Not in this language: " + ", ".join(rest) + "\n\n" + new + perl[m.end():]
open("docs/perl.md", "w", encoding="utf-8").write(perl)
