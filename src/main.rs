use std::convert::{TryFrom, TryInto};
use std::fmt;
use std::error::Error;


#[derive(Debug, Clone, PartialEq)]
struct StudentGrade {
    name: String,
    subject: String,
    score: f64,
}

#[derive(Debug, PartialEq)]
enum GradeError {
    InvalidScore,
    SubjectNotFound,
    EmptyName,
}

impl fmt::Display for GradeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GradeError::InvalidScore => write!(f, "Score must be between 0 and 100"),
            GradeError::SubjectNotFound => write!(f, "Subject not found"),
            GradeError::EmptyName => write!(f, "Student name cannot be empty"),
        }
    }
}

impl Error for GradeError {}


impl TryFrom<(String, String, f64)> for StudentGrade {
    type Error = GradeError;

    fn try_from(value: (String, String, f64)) -> Result<Self, Self::Error> {
        let (name, subject, score) = value;
        
        if name.trim().is_empty() {
            return Err(GradeError::EmptyName);
        }
        if score < 0.0 || score > 100.0 {
            return Err(GradeError::InvalidScore);
        }

        Ok(StudentGrade { name, subject, score })
    }
}


#[derive(Clone)]
struct GradeManager {
    grades: Vec<StudentGrade>,
}

impl GradeManager {
    fn new() -> Self {
        GradeManager { grades: Vec::new() }
    }

    // Add grade
    fn add_grade(&mut self, grade_info: (String, String, f64)) -> Result<(), GradeError> {
        let grade: StudentGrade = grade_info.try_into()?;
        self.grades.push(grade);
        Ok(())
    }

    fn get_student_subject_score(&self, name: &str, subject: &str) -> Option<f64> {
        self.grades.iter()
            .find(|g| g.name == name && g.subject == subject)
            .map(|g| g.score)
    }

    fn get_all_subjects(&self) -> Vec<String> {
        self.grades.iter()
            .map(|g| g.subject.clone())
            .collect::<std::collections::HashSet<_>>()
            .into_iter()
            .collect()
    }

    fn process_subject_grades<'a, F, R>(&'a self, subject: &str, processor: F) -> Result<R, GradeError> 
    where
        F: Fn(Vec<&'a StudentGrade>) -> R,
    {
        let subject_grades: Vec<&'a StudentGrade> = self.grades.iter()
            .filter(|g| g.subject == subject)
            .collect();

        if subject_grades.is_empty() {
            return Err(GradeError::SubjectNotFound);
        }

        Ok(processor(subject_grades))
    }
}

impl IntoIterator for GradeManager {
    type Item = StudentGrade;
    type IntoIter = std::vec::IntoIter<Self::Item>;

    fn into_iter(self) -> Self::IntoIter {
        self.grades.into_iter()
    }
}

struct GradeStatsIterator<I> {
    iter: I,
    count: usize,
    sum: f64,
    min: Option<f64>,
    max: Option<f64>,
}

impl<I> GradeStatsIterator<I> 
where
    I: Iterator<Item = f64>,
{
    fn new(iter: I) -> Self {
        GradeStatsIterator {
            iter,
            count: 0,
            sum: 0.0,
            min: None,
            max: None,
        }
    }

    fn stats(mut self) -> (usize, f64, Option<f64>, Option<f64>) {
        while let Some(score) = self.iter.next() {
            self.count += 1;
            self.sum += score;
            self.min = Some(self.min.map_or(score, |m| m.min(score)));
            self.max = Some(self.max.map_or(score, |m| m.max(score)));
        }
        (self.count, self.sum, self.min, self.max)
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut manager = GradeManager::new();

    manager.add_grade(("Jessie".to_string(), "Math".to_string(), 90.5))?;
    manager.add_grade(("Grace".to_string(), "Math".to_string(), 85.0))?;
    manager.add_grade(("Jessie".to_string(), "English".to_string(), 95.0))?;
    manager.add_grade(("Grace".to_string(), "English".to_string(), 88.0))?;
    manager.add_grade(("Rebecca".to_string(), "Math".to_string(), 76.5))?;



    let zhang_math = manager.get_student_subject_score("Jessie", "Math");
    println!("Jessie's Math score: {}", zhang_math.unwrap_or(0.0));
    let unknown_score = manager.get_student_subject_score("Grace", "Math");
    println!("Grace's Math score: {:?}\n", unknown_score);

    println!("All grades:");
    for grade in manager.clone() {
        println!("{}: {} - {:.1}", grade.name, grade.subject, grade.score);
    }

    // Test getting all subjects
    let subjects = manager.get_all_subjects();
    println!("\nAll subjects: {:?}", subjects);

    // Math score statistics
    let math_stats = manager.process_subject_grades("Math", |grades| {
        let scores = grades.iter().map(|g| g.score);
        let stats_iter = GradeStatsIterator::new(scores);
        let (count, sum, min, max) = stats_iter.stats();
        let avg = sum / count as f64;
        (count, sum, avg, min, max)
    })?;
    println!("\nMath score statistics:");
    println!("Total students: {}", math_stats.0);
    println!("Total score: {:.1}", math_stats.1);
    println!("Average score: {:.2}", math_stats.2);
    println!("Highest score: {:.1}", math_stats.4.unwrap_or(0.0));
    println!("Lowest score: {:.1}", math_stats.3.unwrap_or(0.0));


    let english_ranking = manager.process_subject_grades("English", |grades| {
        let mut sorted = grades;
        sorted.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap());
        sorted
    })?;
    println!("\nEnglish score ranking:");
    for (i, grade) in english_ranking.iter().enumerate() {
        println!("Rank {}: {} - {:.1}", i + 1, grade.name, grade.score);
    }

    Ok(())
}
    
// use std::convert::{TryFrom, TryInto};
// use std::fmt;
// use std::error::Error;

// // 学生成绩结构体
// #[derive(Debug, Clone, PartialEq)]
// struct StudentGrade {
//     name: String,
//     subject: String,
//     score: f64,
// }

// // 自定义错误类型
// #[derive(Debug, PartialEq)]
// enum GradeError {
//     InvalidScore,
//     SubjectNotFound,
//     EmptyName,
// }

// impl fmt::Display for GradeError {
//     fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
//         match self {
//             GradeError::InvalidScore => write!(f, "分数必须在0到100之间"),
//             GradeError::SubjectNotFound => write!(f, "找不到该科目"),
//             GradeError::EmptyName => write!(f, "学生姓名不能为空"),
//         }
//     }
// }

// impl Error for GradeError {}

// // 实现TryFrom用于类型转换和验证
// impl TryFrom<(String, String, f64)> for StudentGrade {
//     type Error = GradeError;

//     fn try_from(value: (String, String, f64)) -> Result<Self, Self::Error> {
//         let (name, subject, score) = value;
        
//         if name.trim().is_empty() {
//             return Err(GradeError::EmptyName);
//         }
//         if score < 0.0 || score > 100.0 {
//             return Err(GradeError::InvalidScore);
//         }

//         Ok(StudentGrade { name, subject, score })
//     }
// }

// // 成绩管理结构体（添加Clone）
// #[derive(Clone)]
// struct GradeManager {
//     grades: Vec<StudentGrade>,
// }

// impl GradeManager {
//     fn new() -> Self {
//         GradeManager { grades: Vec::new() }
//     }

//     // 添加成绩
//     fn add_grade(&mut self, grade_info: (String, String, f64)) -> Result<(), GradeError> {
//         let grade: StudentGrade = grade_info.try_into()?;
//         self.grades.push(grade);
//         Ok(())
//     }

//     // 获取特定成绩（Option）
//     fn get_student_subject_score(&self, name: &str, subject: &str) -> Option<f64> {
//         self.grades.iter()
//             .find(|g| g.name == name && g.subject == subject)
//             .map(|g| g.score)
//     }

//     // 获取所有科目（Iterator）
//     fn get_all_subjects(&self) -> Vec<String> {
//         self.grades.iter()
//             .map(|g| g.subject.clone())
//             .collect::<std::collections::HashSet<_>>()
//             .into_iter()
//             .collect()
//     }

//     // 带生命周期约束的成绩处理方法
//     fn process_subject_grades<'a, F, R>(&'a self, subject: &str, processor: F) -> Result<R, GradeError> 
//     where
//         F: Fn(Vec<&'a StudentGrade>) -> R,
//     {
//         let subject_grades: Vec<&'a StudentGrade> = self.grades.iter()
//             .filter(|g| g.subject == subject)
//             .collect();

//         if subject_grades.is_empty() {
//             return Err(GradeError::SubjectNotFound);
//         }

//         Ok(processor(subject_grades))
//     }
// }

// // 实现迭代器（IntoIterator）
// impl IntoIterator for GradeManager {
//     type Item = StudentGrade;
//     type IntoIter = std::vec::IntoIter<Self::Item>;

//     fn into_iter(self) -> Self::IntoIter {
//         self.grades.into_iter()
//     }
// }

// // 统计迭代器适配器（核心修复：正确处理迭代逻辑）
// struct GradeStatsIterator<I> {
//     iter: I,
//     count: usize,
//     sum: f64,
//     min: Option<f64>,
//     max: Option<f64>,
// }

// impl<I> GradeStatsIterator<I> 
// where
//     I: Iterator<Item = f64>,
// {
//     fn new(iter: I) -> Self {
//         GradeStatsIterator {
//             iter,
//             count: 0,
//             sum: 0.0,
//             min: None,
//             max: None,
//         }
//     }

//     // 修复：先遍历迭代器收集数据，再返回统计结果
//     fn stats(mut self) -> (usize, f64, Option<f64>, Option<f64>) {
//         // 关键步骤：遍历迭代器，更新统计数据
//         while let Some(score) = self.iter.next() {
//             self.count += 1;
//             self.sum += score;
//             self.min = Some(self.min.map_or(score, |m| m.min(score)));
//             self.max = Some(self.max.map_or(score, |m| m.max(score)));
//         }
//         (self.count, self.sum, self.min, self.max)
//     }
// }

// fn main() -> Result<(), Box<dyn Error>> {
//     let mut manager = GradeManager::new();

//     // 添加测试数据
//     manager.add_grade(("张三".to_string(), "数学".to_string(), 90.5))?;
//     manager.add_grade(("李四".to_string(), "数学".to_string(), 85.0))?;
//     manager.add_grade(("张三".to_string(), "英语".to_string(), 95.0))?;
//     manager.add_grade(("李四".to_string(), "英语".to_string(), 88.0))?;
//     manager.add_grade(("王五".to_string(), "数学".to_string(), 76.5))?;

//     // 测试错误场景
//     if let Err(e) = manager.add_grade(("".to_string(), "数学".to_string(), 80.0)) {
//         println!("添加成绩失败: {}", e);
//     }
//     if let Err(e) = manager.add_grade(("赵六".to_string(), "物理".to_string(), 110.0)) {
//         println!("添加成绩失败: {}", e);
//     }

//     // 测试Option获取成绩
//     let zhang_math = manager.get_student_subject_score("张三", "数学");
//     println!("张三的数学成绩: {}", zhang_math.unwrap_or(0.0));
//     let unknown_score = manager.get_student_subject_score("赵六", "数学");
//     println!("赵六的数学成绩: {:?}\n", unknown_score);

//     // 测试迭代器遍历
//     println!("所有成绩:");
//     for grade in manager.clone() {
//         println!("{}: {} - {:.1}", grade.name, grade.subject, grade.score);
//     }

//     // 测试获取所有科目
//     let subjects = manager.get_all_subjects();
//     println!("\n所有科目: {:?}", subjects);

//     // 修复后的数学成绩统计
//     let math_stats = manager.process_subject_grades("数学", |grades| {
//         // 生成分数迭代器
//         let scores = grades.iter().map(|g| g.score);
//         // 创建统计迭代器并计算结果
//         let stats_iter = GradeStatsIterator::new(scores);
//         let (count, sum, min, max) = stats_iter.stats();
//         // 计算平均分（避免除零，此处process已确保grades非空）
//         let avg = sum / count as f64;
//         (count, sum, avg, min, max)
//     })?;
//     println!("\n数学成绩统计:");
//     println!("总人数: {}", math_stats.0);
//     println!("总分: {:.1}", math_stats.1);
//     println!("平均分: {:.2}", math_stats.2);
//     println!("最高分: {:.1}", math_stats.4.unwrap_or(0.0));
//     println!("最低分: {:.1}", math_stats.3.unwrap_or(0.0));

//     // 英语成绩排序
//     let english_ranking = manager.process_subject_grades("英语", |grades| {
//         let mut sorted = grades;
//         sorted.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap());
//         sorted
//     })?;
//     println!("\n英语成绩排名:");
//     for (i, grade) in english_ranking.iter().enumerate() {
//         println!("第{}名: {} - {:.1}", i + 1, grade.name, grade.score);
//     }

//     Ok(())
// }