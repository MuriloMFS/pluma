//! # memory-probe
//!
//! Medição de memória do Pluma.
//!
//! Métrica oficial do projeto (lacuna #3 do plano): **private memory footprint**,
//! a soma da memória privada comprometida (`PrivateUsage`) de todos os processos
//! do browser. É a mesma base usada pelo Chromium no Windows e não é inflada por
//! DLLs compartilhadas, ao contrário do "working set".
//!
//! O crate também mede outros browsers (por nome do executável), para os
//! comparativos do CI (lacuna #4).

/// Memória física do sistema.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SystemMemory {
    pub total_bytes: u64,
    pub available_bytes: u64,
}

/// Memória de um processo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessMemory {
    pub pid: u32,
    pub name: String,
    /// Memória privada comprometida (métrica oficial).
    pub private_bytes: u64,
    /// Working set (para referência; é o que o Gerenciador de Tarefas mostra como "memória" bruta).
    pub working_set_bytes: u64,
}

/// Informação básica de processo, usada para montar árvores.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessEntry {
    pub pid: u32,
    pub parent_pid: u32,
    pub name: String,
}

/// Soma da memória de um conjunto de processos.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Footprint {
    pub processes: Vec<ProcessMemory>,
}

impl Footprint {
    pub fn private_bytes(&self) -> u64 {
        self.processes.iter().map(|p| p.private_bytes).sum()
    }
    pub fn working_set_bytes(&self) -> u64 {
        self.processes.iter().map(|p| p.working_set_bytes).sum()
    }
    pub fn process_count(&self) -> usize {
        self.processes.len()
    }
}

/// Devolve `root` e todos os seus descendentes (filhos, netos…), na ordem em que aparecem.
///
/// Função pura, testável: recebe a lista de processos já enumerada.
pub fn descendants_of(root: u32, all: &[ProcessEntry]) -> Vec<u32> {
    let mut result = vec![root];
    let mut i = 0;
    while i < result.len() {
        let parent = result[i];
        for p in all {
            // O PID 0 (System Idle) é "pai" de si mesmo; evita laços.
            if p.parent_pid == parent && p.pid != parent && !result.contains(&p.pid) {
                result.push(p.pid);
            }
        }
        i += 1;
    }
    result
}

/// Formata bytes em MiB com uma casa decimal.
pub fn format_mib(bytes: u64) -> String {
    format!("{:.1} MiB", bytes as f64 / (1024.0 * 1024.0))
}

#[cfg(windows)]
mod platform {
    use super::*;
    use windows::Win32::Foundation::{CloseHandle, HANDLE};
    use windows::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
    };
    use windows::Win32::System::ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS, PROCESS_MEMORY_COUNTERS_EX};
    use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    use windows::Win32::System::Threading::{OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION};

    pub fn system_memory() -> Option<SystemMemory> {
        let mut status = MEMORYSTATUSEX { dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
        unsafe { GlobalMemoryStatusEx(&mut status) }.ok()?;
        Some(SystemMemory { total_bytes: status.ullTotalPhys, available_bytes: status.ullAvailPhys })
    }

    pub fn list_processes() -> Vec<ProcessEntry> {
        let mut out = Vec::new();
        let Ok(snapshot) = (unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) }) else {
            return out;
        };
        let mut entry = PROCESSENTRY32W { dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let mut ok = unsafe { Process32FirstW(snapshot, &mut entry) }.is_ok();
        while ok {
            let len = entry.szExeFile.iter().position(|&c| c == 0).unwrap_or(entry.szExeFile.len());
            out.push(ProcessEntry {
                pid: entry.th32ProcessID,
                parent_pid: entry.th32ParentProcessID,
                name: String::from_utf16_lossy(&entry.szExeFile[..len]),
            });
            ok = unsafe { Process32NextW(snapshot, &mut entry) }.is_ok();
        }
        unsafe {
            let _ = CloseHandle(snapshot);
        }
        out
    }

    pub fn process_memory(pid: u32) -> Option<(u64, u64)> {
        let handle: HANDLE = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) }.ok()?;
        let mut counters = PROCESS_MEMORY_COUNTERS_EX {
            cb: std::mem::size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32,
            ..Default::default()
        };
        let result = unsafe {
            GetProcessMemoryInfo(
                handle,
                &mut counters as *mut PROCESS_MEMORY_COUNTERS_EX as *mut PROCESS_MEMORY_COUNTERS,
                counters.cb,
            )
        };
        unsafe {
            let _ = CloseHandle(handle);
        }
        result.ok()?;
        Some((counters.PrivateUsage as u64, counters.WorkingSetSize as u64))
    }
}

#[cfg(not(windows))]
mod platform {
    use super::*;
    pub fn system_memory() -> Option<SystemMemory> {
        None
    }
    pub fn list_processes() -> Vec<ProcessEntry> {
        Vec::new()
    }
    pub fn process_memory(_pid: u32) -> Option<(u64, u64)> {
        None
    }
}

/// Memória física total e disponível.
pub fn system_memory() -> Option<SystemMemory> {
    platform::system_memory()
}

/// Lista todos os processos do sistema.
pub fn list_processes() -> Vec<ProcessEntry> {
    platform::list_processes()
}

/// Mede um conjunto de PIDs. Processos que já terminaram ou não podem ser abertos são ignorados.
pub fn measure_pids(pids: &[u32]) -> Footprint {
    let names: std::collections::HashMap<u32, String> =
        list_processes().into_iter().map(|p| (p.pid, p.name)).collect();
    let processes = pids
        .iter()
        .filter_map(|&pid| {
            let (private_bytes, working_set_bytes) = platform::process_memory(pid)?;
            Some(ProcessMemory {
                pid,
                name: names.get(&pid).cloned().unwrap_or_default(),
                private_bytes,
                working_set_bytes,
            })
        })
        .collect();
    Footprint { processes }
}

/// Mede um processo e todos os seus descendentes.
pub fn measure_tree(root_pid: u32) -> Footprint {
    let all = list_processes();
    measure_pids(&descendants_of(root_pid, &all))
}

/// Mede todos os processos cujo executável tem esse nome (sem diferenciar maiúsculas),
/// ex.: `"chrome.exe"`, `"msedge.exe"`.
pub fn measure_by_name(exe_name: &str) -> Footprint {
    let pids: Vec<u32> = list_processes()
        .into_iter()
        .filter(|p| p.name.eq_ignore_ascii_case(exe_name))
        .map(|p| p.pid)
        .collect();
    measure_pids(&pids)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(pid: u32, parent_pid: u32) -> ProcessEntry {
        ProcessEntry { pid, parent_pid, name: format!("p{pid}") }
    }

    #[test]
    fn descendants_include_grandchildren_and_ignore_others() {
        let all = vec![entry(1, 0), entry(10, 1), entry(11, 1), entry(100, 10), entry(50, 2), entry(0, 0)];
        assert_eq!(descendants_of(1, &all), vec![1, 10, 11, 100]);
        assert_eq!(descendants_of(2, &all), vec![2, 50]);
    }

    #[test]
    fn descendants_handle_self_parent_and_cycles() {
        let all = vec![entry(0, 0), entry(5, 6), entry(6, 5)];
        assert_eq!(descendants_of(0, &all), vec![0]);
        assert_eq!(descendants_of(5, &all), vec![5, 6]);
    }

    #[test]
    fn footprint_sums() {
        let f = Footprint {
            processes: vec![
                ProcessMemory { pid: 1, name: "a".into(), private_bytes: 10, working_set_bytes: 20 },
                ProcessMemory { pid: 2, name: "b".into(), private_bytes: 5, working_set_bytes: 7 },
            ],
        };
        assert_eq!(f.private_bytes(), 15);
        assert_eq!(f.working_set_bytes(), 27);
        assert_eq!(f.process_count(), 2);
        assert_eq!(format_mib(1024 * 1024 * 3 / 2), "1.5 MiB");
    }

    #[cfg(windows)]
    #[test]
    fn measures_current_process_and_system() {
        let sys = system_memory().expect("GlobalMemoryStatusEx");
        assert!(sys.total_bytes > 0 && sys.available_bytes <= sys.total_bytes);
        let me = measure_tree(std::process::id());
        assert!(me.private_bytes() > 0, "o próprio processo deve ter memória privada");
    }
}
