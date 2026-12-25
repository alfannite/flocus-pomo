//! Logika pomodoro murni. Waktu selalu diberikan dari luar (milidetik jam dinding),
//! supaya bisa dites dan tetap benar setelah komputer sleep.

use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Phase {
    Focus,
    ShortBreak,
    LongBreak,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plan {
    pub focus_min: u32,
    pub short_min: u32,
    pub long_min: u32,
    /// Istirahat panjang setelah sekian sesi fokus.
    pub long_every: u32,
}

impl Plan {
    fn total_ms(&self, phase: Phase) -> i64 {
        let min = match phase {
            Phase::Focus => self.focus_min,
            Phase::ShortBreak => self.short_min,
            Phase::LongBreak => self.long_min,
        };
        i64::from(min) * 60_000
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Run {
    Paused { left: i64 },
    Running { end: i64, last_seen: i64 },
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct View {
    pub phase: Phase,
    pub running: bool,
    pub left_sec: i64,
    pub total_sec: i64,
    /// Sesi fokus yang selesai dalam putaran ini.
    pub done: u32,
    pub long_every: u32,
}

pub struct Timer {
    plan: Plan,
    phase: Phase,
    run: Run,
    done: u32,
}

impl Timer {
    pub fn new(plan: Plan) -> Self {
        let left = plan.total_ms(Phase::Focus);
        Self { plan, phase: Phase::Focus, run: Run::Paused { left }, done: 0 }
    }

    fn left(&self, now: i64) -> i64 {
        match self.run {
            Run::Paused { left } => left,
            Run::Running { end, .. } => (end - now).max(0),
        }
    }

    pub fn is_running(&self) -> bool {
        matches!(self.run, Run::Running { .. })
    }

    pub fn start(&mut self, now: i64) {
        if let Run::Paused { left } = self.run {
            self.run = Run::Running { end: now + left, last_seen: now };
        }
    }

    pub fn toggle(&mut self, now: i64) {
        if self.is_running() {
            self.run = Run::Paused { left: self.left(now) };
        } else {
            self.start(now);
        }
    }

    pub fn reset(&mut self) {
        self.run = Run::Paused { left: self.plan.total_ms(self.phase) };
    }

    /// Lompat ke sesi berikutnya. Fokus yang dilewati tidak dihitung selesai.
    pub fn skip(&mut self) {
        let next = match self.phase {
            Phase::Focus => Phase::ShortBreak,
            _ => Phase::Focus,
        };
        self.enter(next);
    }

    /// Dipanggil berkala. Mengembalikan sesi yang baru selesai, paling banyak satu,
    /// walaupun komputer tidur jauh lebih lama dari sisa waktunya.
    pub fn tick(&mut self, now: i64) -> Option<Phase> {
        let Run::Running { end, last_seen } = &mut self.run else {
            return None;
        };
        if now < *last_seen {
            // Jam sistem dimundurkan: geser juga batas akhirnya.
            *end -= *last_seen - now;
        }
        *last_seen = now;
        if now < *end {
            return None;
        }

        let finished = self.phase;
        let next = match finished {
            Phase::Focus => {
                self.done += 1;
                if self.done >= self.plan.long_every {
                    Phase::LongBreak
                } else {
                    Phase::ShortBreak
                }
            }
            _ => Phase::Focus,
        };
        self.enter(next);
        Some(finished)
    }

    fn enter(&mut self, phase: Phase) {
        if self.phase == Phase::LongBreak {
            self.done = 0;
        }
        self.phase = phase;
        self.reset();
    }

    /// Durasi baru langsung berlaku bila sesi belum dimulai; sesi yang sedang
    /// berjalan atau dijeda di tengah tidak diubah.
    pub fn set_plan(&mut self, plan: Plan) {
        let untouched = self.run == Run::Paused { left: self.plan.total_ms(self.phase) };
        self.plan = plan;
        if untouched {
            self.reset();
        }
    }

    pub fn view(&self, now: i64) -> View {
        let left = self.left(now);
        View {
            phase: self.phase,
            running: self.is_running(),
            left_sec: (left + 999) / 1000,
            total_sec: (self.plan.total_ms(self.phase) / 1000).max((left + 999) / 1000),
            done: self.done,
            long_every: self.plan.long_every,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MIN: i64 = 60_000;
    const T0: i64 = 1_800_000_000_000;

    fn timer() -> Timer {
        Timer::new(Plan { focus_min: 25, short_min: 5, long_min: 15, long_every: 4 })
    }

    #[test]
    fn hitung_mundur_dan_selesai_tepat_waktu() {
        let mut t = timer();
        t.start(T0);
        assert_eq!(t.tick(T0 + 25 * MIN - 1), None);
        assert_eq!(t.view(T0 + 25 * MIN - 1).left_sec, 1);
        assert_eq!(t.tick(T0 + 25 * MIN), Some(Phase::Focus));
        let v = t.view(T0 + 25 * MIN);
        assert_eq!((v.phase, v.running, v.left_sec, v.done), (Phase::ShortBreak, false, 300, 1));
    }

    #[test]
    fn jeda_membekukan_sisa_waktu() {
        let mut t = timer();
        t.start(T0);
        t.toggle(T0 + 10 * MIN);
        assert_eq!(t.tick(T0 + 90 * MIN), None);
        assert_eq!(t.view(T0 + 90 * MIN).left_sec, 15 * 60);
        t.toggle(T0 + 90 * MIN);
        assert_eq!(t.tick(T0 + 105 * MIN), Some(Phase::Focus));
    }

    #[test]
    fn sleep_sebentar_tetap_dihitung() {
        let mut t = timer();
        t.start(T0);
        t.tick(T0 + MIN);
        // Tidak ada tick selama 10 menit karena komputer tidur.
        assert_eq!(t.tick(T0 + 11 * MIN), None);
        assert_eq!(t.view(T0 + 11 * MIN).left_sec, 14 * 60);
    }

    #[test]
    fn sleep_melewati_akhir_hanya_menyelesaikan_satu_sesi() {
        let mut t = timer();
        t.start(T0);
        t.tick(T0 + MIN);
        let bangun = T0 + 8 * 60 * MIN;
        assert_eq!(t.tick(bangun), Some(Phase::Focus));
        assert_eq!(t.tick(bangun + 250), None);
        // Istirahat yang dimulai setelah bangun mendapat durasi penuh.
        t.start(bangun + 250);
        assert_eq!(t.view(bangun + 250).left_sec, 5 * 60);
        assert_eq!(t.view(bangun + 250).done, 1);
    }

    #[test]
    fn sleep_saat_dijeda_tidak_mengubah_apa_pun() {
        let mut t = timer();
        t.start(T0);
        t.toggle(T0 + 5 * MIN);
        assert_eq!(t.tick(T0 + 600 * MIN), None);
        assert_eq!(t.view(T0 + 600 * MIN).left_sec, 20 * 60);
    }

    #[test]
    fn jam_sistem_dimundurkan_tidak_memperpanjang_sesi() {
        let mut t = timer();
        t.start(T0);
        t.tick(T0 + 5 * MIN);
        t.tick(T0 - 55 * MIN); // mundur satu jam
        assert_eq!(t.view(T0 - 55 * MIN).left_sec, 20 * 60);
        assert_eq!(t.tick(T0 - 35 * MIN), Some(Phase::Focus));
    }

    #[test]
    fn istirahat_panjang_setelah_empat_fokus_lalu_putaran_baru() {
        let mut t = timer();
        let mut now = T0;
        let mut breaks = vec![];
        for _ in 0..4 {
            t.start(now);
            now += 25 * MIN;
            assert_eq!(t.tick(now), Some(Phase::Focus));
            breaks.push(t.view(now).phase);
            t.start(now);
            now += 15 * MIN;
            assert!(t.tick(now).is_some());
        }
        assert_eq!(breaks[..3], [Phase::ShortBreak; 3]);
        assert_eq!(breaks[3], Phase::LongBreak);
        assert_eq!((t.view(now).phase, t.view(now).done), (Phase::Focus, 0));
    }

    #[test]
    fn lewati_tidak_menambah_hitungan() {
        let mut t = timer();
        t.start(T0);
        t.skip();
        let v = t.view(T0);
        assert_eq!((v.phase, v.running, v.done), (Phase::ShortBreak, false, 0));
        t.skip();
        assert_eq!(t.view(T0).phase, Phase::Focus);
    }

    #[test]
    fn durasi_baru_hanya_berlaku_bila_belum_dimulai() {
        let baru = Plan { focus_min: 50, short_min: 10, long_min: 20, long_every: 2 };
        let mut t = timer();
        t.set_plan(baru);
        assert_eq!(t.view(T0).left_sec, 50 * 60);

        let mut t = timer();
        t.start(T0);
        t.set_plan(baru);
        assert_eq!(t.view(T0).left_sec, 25 * 60);
    }
}
