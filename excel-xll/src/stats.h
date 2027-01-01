/* Stateless statistical worksheet adapters. Input copies and output ownership follow xll.c. */
static XLOPER12 *stats_an(const RmStatsAnovaResult *r) {
    double v[] = {r->ss_between, r->ss_within, r->ss_total, r->df_between, r->df_within, r->ms_between, r->ms_within, r->f, r->p_value, r->eta_squared, r->omega_squared};
    return numbers(v, sizeof v / sizeof v[0]);
}
static XLOPER12 *stats_kw(const RmStatsKruskalWallisResult *r) {
    double v[] = {r->h, r->df, r->p_value, r->tie_correction};
    return numbers(v, sizeof v / sizeof v[0]);
}
static XLOPER12 *stats_ft(const RmStatsFTestResult *r) {
    double v[] = {r->statistic, r->df1, r->df2, r->p_less, r->p_greater, r->p_two_sided};
    return numbers(v, sizeof v / sizeof v[0]);
}
static XLOPER12 *stats_lv(const RmStatsLeveneResult *r) {
    double v[] = {r->statistic, r->df1, r->df2, r->p};
    return numbers(v, sizeof v / sizeof v[0]);
}
static XLOPER12 *stats_bt(const RmStatsBartlettResult *r) {
    double v[] = {r->statistic, r->df, r->p};
    return numbers(v, sizeof v / sizeof v[0]);
}
static XLOPER12 *stats_cat(const RmStatsCategorical *r) {
    double v[] = {r->statistic, r->df, r->p_value, r->min_expected};
    return numbers(v, sizeof v / sizeof v[0]);
}
static XLOPER12 *stats_desc(const RmStatsSampleSummary *r) {
    double v[] = {(double)r->count, r->mean, r->variance, r->std_dev, r->std_error, r->mean_low, r->mean_high, r->smallest, r->q1, r->median, r->q3, r->largest, r->iqr, r->skewness, (double)r->has_skewness, r->kurtosis, (double)r->has_kurtosis};
    return numbers(v, sizeof v / sizeof v[0]);
}
static XLOPER12 *stats_cmp(const RmStatsGroupComparison *r) {
    double v[] = {(double)r->count_x, (double)r->count_y, r->mean_x, r->mean_y, r->difference, r->t, r->df, r->p_two_sided, r->difference_low, r->difference_high, r->cohen_d, r->hedges_g, r->g_low, r->g_high};
    return numbers(v, sizeof v / sizeof v[0]);
}
static XLOPER12 *stats_paired(const RmStatsPairedComparison *r) {
    double v[] = {(double)r->count, r->mean_difference, r->sd_difference, r->t, r->df, r->p_two_sided, r->difference_low, r->difference_high, r->effect_dz, r->dz_low, r->dz_high};
    return numbers(v, sizeof v / sizeof v[0]);
}
/* Counts must be exactly representable worksheet integers, below 2^53. */
static int stats_counts(Inputs *in) {
    in->counts = calloc(in->x.len + 1, sizeof *in->counts);
    if (in->counts == NULL) { return 0; }
    for (size_t i = 0; i < in->x.len; ++i) {
        double v = in->x.data[i];
        if (!(v >= 0 && v < 9007199254740992) || floor(v) != v) { return 0; }
        in->counts[i] = (uint64_t)v;
    }
    return 1;
}
#define SG LXY
#define SC (in.x.cols == 0 ? 0 : in.x.len / in.x.cols), in.x.cols
#define MAKE_AN(name) WRAP(name, AN, SG, size_array(&in.y, &in.sizes), rm_stats_##name(DX, in.sizes, in.y.len, &in.an, NULL), stats_an(&in.an))
#define MAKE_ANS(name) WRAP(name, ANS, LXY && read_cells(s, &in.c1, 1), size_array(&in.x, &in.sizes) && in.x.len == in.y.len && in.x.len == in.c1.len, rm_stats_##name(in.sizes, in.y.data, in.c1.data, in.x.len, &in.an, NULL), stats_an(&in.an))
#define MAKE_BT(name) WRAP(name, BT, SG, size_array(&in.y, &in.sizes), rm_stats_##name(DX, in.sizes, in.y.len, &in.bt, NULL), stats_bt(&in.bt))
#define MAKE_BTS(name) WRAP(name, BTS, LXY, size_array(&in.x, &in.sizes) && in.x.len == in.y.len, rm_stats_##name(in.sizes, in.y.data, in.x.len, &in.bt, NULL), stats_bt(&in.bt))
#define MAKE_BF(name) WRAP(name, BF, SG && scratch_alloc(&in, 2 * in.x.len), size_array(&in.y, &in.sizes), rm_stats_##name(DX, in.sizes, in.y.len, DS, &in.lv, NULL), stats_lv(&in.lv))
#define MAKE_LV(name) WRAP(name, LV, SG && scratch_alloc(&in, 2 * in.x.len), CA && size_array(&in.y, &in.sizes), rm_stats_##name(DX, in.sizes, in.y.len, ca, b, DS, &in.lv, NULL), stats_lv(&in.lv))
#define MAKE_KW(name) WRAP(name, KW, SG && scratch_alloc(&in, 2 * in.x.len) && order_alloc(&in, in.x.len), size_array(&in.y, &in.sizes), rm_stats_##name(DX, in.sizes, in.y.len, DS, in.order, in.x.len, &in.kw, NULL), stats_kw(&in.kw))
#define MAKE_FT(name) WRAP(name, FT, LXY, 1, rm_stats_##name(DX, DY, &in.ft, NULL), stats_ft(&in.ft))
#define MAKE_DESC(name) WRAP(name, DESC, RX && scratch_alloc(&in, in.x.len), 1, rm_stats_##name(DX, a, DS, &in.desc, NULL), stats_desc(&in.desc))
#define MAKE_CMP(name) WRAP(name, CMP, LXY, 1, rm_stats_##name(DX, DY, a, &in.cmp, NULL), stats_cmp(&in.cmp))
#define MAKE_PAI(name) WRAP(name, PAI, LXY, 1, rm_stats_##name(DX, DY, a, &in.paired, NULL), stats_paired(&in.paired))
#define MAKE_CG(name) WRAP(name, CG, LXY, stats_counts(&in) && SA, rm_stats_##name(in.counts, in.x.len, DY, sa, &in.cat, NULL), stats_cat(&in.cat))
#define MAKE_GG(name) WRAP(name, GG, LXY, stats_counts(&in) && SA, rm_stats_##name(in.counts, in.x.len, DY, sa, &in.cat, NULL), stats_cat(&in.cat))
#define MAKE_CU(name) WRAP(name, CU, RX, stats_counts(&in), rm_stats_##name(in.counts, in.x.len, &in.cat, NULL), stats_cat(&in.cat))
#define MAKE_CI(name) WRAP(name, CI, RX, stats_counts(&in) && CA, rm_stats_##name(in.counts, SC, ca, &in.cat, NULL), stats_cat(&in.cat))
#define MAKE_GI(name) WRAP(name, GI, RX, stats_counts(&in), rm_stats_##name(in.counts, SC, &in.cat, NULL), stats_cat(&in.cat))
#define MAKE_CVS(name) WRAP(name, CVS, RX, stats_counts(&in), rm_stats_##name(in.counts, SC, &value, NULL), number(value))
#define MAKE_EC(name) WRAP(name, EC, RX && alloc_out(&in, in.x.len), stats_counts(&in), rm_stats_##name(in.counts, SC, in.o.data, in.o.len, NULL), vector(&in.o))
#define MAKE_PHI(name) WRAP(name, PHI, RX, stats_counts(&in) && in.x.len == 4, rm_stats_##name(in.counts[0], in.counts[1], in.counts[2], in.counts[3], &value, NULL), number(value))
#define MAKE_MC(name) WRAP(name, MC, RX, stats_counts(&in) && in.x.len == 2 && CA, rm_stats_##name(in.counts[0], in.counts[1], ca, &test, NULL), TEST)
#define MAKE_PA(name) WRAP(name, PA, RX && alloc_out(&in, in.x.len) && order_alloc(&in, in.x.len), CA, rm_stats_##name(DX, ca, in.o.data, in.o.len, in.order, in.x.len, NULL), vector(&in.o))
static XLOPER12 *stats_flags(Inputs *in, size_t count) {
    for (size_t i = 0; i < in->x.len; ++i) { in->o.data[i] = in->fx[i]; }
    in->o.data[in->x.len] = (double)count;
    return vector(&in->o);
}
static int stats_flag_alloc(Inputs *in) {
    in->fx = calloc(in->x.len + 1, sizeof *in->fx);
    return in->fx != NULL;
}
#define MAKE_REJ(name) WRAP(name, REJ, RX && alloc_out(&in, in.x.len + 1) && order_alloc(&in, in.x.len) && stats_flag_alloc(&in), read_code(b, &cb), rm_stats_##name(DX, a, cb, in.fx, in.x.len, in.order, in.x.len, &sa, NULL), stats_flags(&in, sa))

/* Summary counts need no cell allocation, so accept exact worksheet integers below 2^53. */
static int stats_count(double v, size_t *out) {
    if (!(v >= 0 && v < 9007199254740992) || floor(v) != v) { return 0; }
    *out = (size_t)v; return 1;
}
static XLOPER12 *stats_t(const RmStatsTTestResult *r) {
    double v[] = {r->statistic, r->df, r->p_two_sided, r->p_less, r->p_greater, r->estimate, r->standard_error, r->ci_low, r->ci_high};
    return numbers(v, sizeof v / sizeof v[0]);
}
#define MAKE_T1(name) WRAP(name, T1, RX, 1, rm_stats_##name(DX, a, b, &in.tt, NULL), stats_t(&in.tt))
#define MAKE_T2(name) WRAP(name, T2, LXY, CA, rm_stats_##name(DX, DY, ca, b, &in.tt, NULL), stats_t(&in.tt))
#define MAKE_TP(name) WRAP(name, TP, LXY, 1, rm_stats_##name(DX, DY, a, &in.tt, NULL), stats_t(&in.tt))
#define MAKE_T1S(name) WRAP(name, T1S, 1, stats_count(n1, &sa), rm_stats_##name(m1, s1, sa, a, b, &in.tt, NULL), stats_t(&in.tt))
#define MAKE_T2S(name) WRAP(name, T2S, 1, stats_count(n1, &sa) && stats_count(n2, &sb) && CA, rm_stats_##name(m1, s1, sa, m2, s2, sb, ca, b, &in.tt, NULL), stats_t(&in.tt))
#define MAKE_VER(name) \
    EXPORT XLOPER12 *WINAPI xll_##name(void); \
    EXPORT XLOPER12 *WINAPI xll_##name(void) { \
        static _Thread_local XCHAR buffer[256]; \
        text(&result, buffer, rm_stats_##name()); return &result; \
    }
