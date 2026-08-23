use std::vec;

use schedust::server::scheduler::Processes;
use schedust::shared::job::Job;
use schedust::shared::process::Process;

use schedust::shared::sheet::Sheet;
use schedust::shared::tasks::print::PrintTask;
use schedust::shared::tasks::task::Task;

#[tokio::main]
async fn main() {
    // Create a new task
    let process1 = Process::new(
        "process1",
        "* * * * * *",
        vec![Job::new(
            "Print Message",
            "Printer",
            "local",
            PrintTask::new("SENDING EMAIL").into(),
            vec![],
        )],
    );

    let process2 = Process::new(
        "process2",
        "* * * * * *",
        vec![Job::new(
            "Print Message",
            "Printer",
            "local",
            PrintTask::new("SENDING EMAIL").into(),
            vec![],
        )],
    );

    // let process2 = Process::new(
    //     "process2",
    //     "1/3 * * * * *",
    //     "local",
    //     SequentialTask::new(vec![
    //         PrintTask::new("Starting Process2").to_task(),
    //         ParallelTask::new(vec![
    //             PrintTask::new("1").to_task(),
    //             DelayTask::new(1).to_task(),
    //             PrintTask::new("2").to_task(),
    //             DelayTask::new(1).to_task(),
    //             PrintTask::new("3").to_task(),
    //             DelayTask::new(1).to_task(),
    //             PrintTask::new("4").to_task(),
    //             DelayTask::new(1).to_task(),
    //             PrintTask::new("5").to_task(),
    //             DelayTask::new(1).to_task(),
    //             PrintTask::new("6").to_task(),
    //             DelayTask::new(1).to_task(),
    //             PrintTask::new("7").to_task(),
    //             DelayTask::new(1).to_task(),
    //             PrintTask::new("8").to_task(),
    //             DelayTask::new(1).to_task(),
    //             PrintTask::new("9").to_task(),
    //         ])
    //         .to_task(),
    //         PrintTask::new("Completed Process2!").to_task(),
    //     ])
    //     .to_task(),
    // )
    // .to_ref();

    let tasks: Task = PrintTask::new("Starting Process2").into();

    // Starting the task creation
    let sheet = Sheet::new(
        "Sheet1".into(),
        vec![Process::new(
            "Process1",
            "1/3 * * * * *",
            vec![Job::new("Job1", "", "local", tasks, vec![])],
        )],
    );

    use std::io::Write;
    let s = serde_yaml::to_string(&process2).unwrap();
    let mut file = std::fs::File::create("results.yaml").unwrap();
    write!(file, "{}", s).unwrap();

    // let processes_str = std::fs::read_to_string("task.yaml").unwrap();
    // let processes: Vec<Process> = serde_yaml::from_str(&processes_str).unwrap();

    // Ending the task creation

    // Starting

    // Create a new scheduler
    let mut scheduler = schedust::server::scheduler::Scheduler::new().await;

    let processes = vec![process1, process2];

    // Add the task to the scheduler
    for process in processes {
        scheduler.add_process(process).await;
    }

    // Run the web-server
    let process_list: Processes = scheduler.get_process_list().await;
    tokio::task::spawn(schedust::server::webserver::start(process_list.clone()));

    // for _ in 0..4 {
    //     scheduler.run_once().await;
    //     tokio::time::sleep(Duration::from_secs(1)).await;
    // }

    // Run indefinitely
    scheduler.run().await;
}
