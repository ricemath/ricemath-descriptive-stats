"""Generate Java downcalls from this repository's C header (standard library only)."""
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
PACKAGE = ROOT / 'java/src/main/java/com/ricemath/descriptivestats'
HEADER = (ROOT / 'capi/include/ricemath_descriptive_stats.h').read_text()


def camel(name):
    """Use the Java spelling of a C base name."""
    first, *rest = name.split('_')
    return first + ''.join(s.title() for s in rest)


def prototypes():
    """Read declarations, including argument types and parameter names."""
    for match in re.finditer(r'int32_t rm_stats_(\w+)\(([^;]+)\); /\* (.*?) \*/', HEADER):
        name, args, doc = match.groups()
        if name == 'error_kind':
            continue
        params = []
        for arg in args.split(', '):
            m = re.fullmatch(r'(.+?)(\w+)', arg)
            params.append((m[1].strip(), m[2]))
        yield name, params, doc


def generate():
    """Write typed methods; native buffers and output structs never escape."""
    lines = ['package com.ricemath.descriptivestats;', '',
             'import java.lang.foreign.MemoryLayout;',
             'import java.lang.foreign.MemorySegment;',
             'import static com.ricemath.descriptivestats.Native.*;', '',
             '/** Statistics with native precision and caller-owned Java arrays. */',
             'public final class Stats {', '    private Stats() { }']
    for name, fields, typ in [('TestResult', ['statistic', 'pValue'], 'double'),
                               ('TestResultF32', ['statistic', 'pValue'], 'float'),
                               ('Interval', ['lower', 'upper'], 'double'),
                               ('IntervalF32', ['lower', 'upper'], 'float')]:
        lines += ['    /** Immutable native result.']
        lines += [f'     * @param {f} {f} component' for f in fields]
        lines += ['     */', f'    public record {name}({", ".join(typ + " " + f for f in fields)}) {{ }}']
    for name, params, doc in prototypes():
        f32 = name.endswith('_f32')
        base = name.removesuffix('_f32')
        method = camel(base)
        if f32 and base in ('fisher_exact', 'fisher_conditional_odds_ratio'):
            method += 'F32'
        vector = any(n == 'out_len' for _, n in params)
        outtype = next((t for t, n in params if n == 'out'), None)
        result = 'void' if vector or outtype is None else outtype.replace('*', '').strip()
        result = result.replace('RmStats', '')
        inputs = [(t, n) for t, n in params if not n.endswith('_len')
                  and n != 'detail' and (n != 'out' or vector)]
        def java_type(t):
            if '*' in t:
                return ('long' if 'size_t' in t or 'uint64_t' in t else
                        'float' if 'float' in t else 'double') + '[]'
            return {'int32_t': 'int', 'float': 'float', 'double': 'double'}[t]
        lines += [f'    /** {doc}']
        for t, n in inputs:
            lines += [f'     * @param {n} {"caller array; mutable native buffers are copied back on success" if "*" in t else "option code or value, as described in the user page"}']
        if result != 'void':
            lines += [f'     * @return {doc}']
        lines += ['     * @throws StatsException if the native library rejects the call', '     */',
                  f'    public static {result} {method}({", ".join(java_type(t) + " " + n for t, n in inputs)}) {{',
                  '        try (Call c = new Call()) {']
        for t, n in inputs:
            if '*' in t:
                if n == 'table':
                    lines += ['            if (table.length != 4) { throw new IllegalArgumentException("table must have four counts"); }']
                expression = f'c.indices({n}, data.length)' if 'size_t' in t else f'c.buffer({n}, {str(not t.startswith("const")).lower()})'
                lines += [f'            MemorySegment {n}Buffer = {expression};']
        if result != 'void':
            lines += ['            MemorySegment outBuffer = c.arena.allocate(16, 8);']
        layouts, values = [], []
        for t, n in params:
            layouts.append('P' if '*' in t else 'SIZE' if t == 'size_t' else
                           {'int32_t': 'I', 'float': 'F', 'double': 'D'}[t])
            values.append('c.detail' if n == 'detail' else
                          f'Native.size({n[:-4]}.length)' if n.endswith('_len') else
                          n + 'Buffer' if '*' in t else n)
        lines += [f'            c.finish((int) Native.invoke("rm_stats_{name}", I,',
                  '                new MemoryLayout[] {' + ', '.join(layouts) + '},',
                  '                ' + ', '.join(values) + '));']
        if result != 'void':
            layout = 'F' if f32 else 'D'
            if result in ('double', 'float'):
                expression = f'outBuffer.get({layout}, 0)'
            else:
                expression = f'new {result}(outBuffer.get({layout}, 0), outBuffer.get({layout}, {4 if f32 else 8}))'
            lines += ['            return ' + expression + ';']
        lines += ['        }', '    }']
    lines += ['    /** Classify an encoded C error.', '     * @param code encoded C error',
              '     * @return its category', '     */',
              '    public static StatsException.Kind errorKind(int code) {',
              '        return StatsException.classify((int) Native.invoke("rm_stats_error_kind", I, new MemoryLayout[] {I}, code));', '    }',
              '    /** Name an encoded C error.', '     * @param code encoded C error',
              '     * @return native category name', '     */',
              '    public static String errorKindName(int code) {',
              '        return Native.text("rm_stats_error_kind_name", new MemoryLayout[] {I}, code);', '    }',
              '    /** Native library version.', '     * @return version string', '     */',
              '    public static String version() {',
              '        return Native.text("rm_stats_version", new MemoryLayout[0]);', '    }', '}']
    (PACKAGE / 'Stats.java').write_text('\n'.join(lines) + '\n')


if __name__ == '__main__':
    generate()
