// Copyright 2026 mpi_wrap_gen C. Pospiech
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// File: reduce.rs
// Description: ~/tools/Rust/mpi_wrap_gen/src/mess_size/reduce.rs
// Author: Dr. Christoph Pospiech

use super::*;
use crate::config::create_xlanguage;

fn reduce_call_info(name: &str) -> MpiCallInfo {
    let mut parameters = vec![
        "const void* sendbuf".to_string(),
        "void* recvbuf".to_string(),
        "int count".to_string(),
        "MPI_Datatype datatype".to_string(),
        "MPI_Op op".to_string(),
        "int root".to_string(),
        "MPI_Comm comm".to_string(),
    ];
    if name == "Ireduce" {
        parameters.push("MPI_Request *request".to_string());
    }
    (name.to_string(), parameters)
}

#[test]
fn test_reduce_c() -> Result<()> {
    for name in ["Reduce", "Ireduce"] {
        let call_info = reduce_call_info(name);
        let code = generate_mess_size_code(&call_info, &create_xlanguage(Languages::C, 0))?;
        assert_eq!(
            code,
            concat!(
                "MPI_Count message_size = 0;\n",
                "if (root != MPI_PROC_NULL) {\n",
                "int datatype_size;\n",
                "PMPI_Type_size(datatype, &datatype_size);\n",
                "message_size =  (MPI_Count) count * datatype_size;\n",
                "        }"
            )
        );
    }
    Ok(())
}

#[test]
fn test_reduce_fortran() -> Result<()> {
    for name in ["Reduce", "Ireduce"] {
        let call_info = reduce_call_info(name);
        let code = generate_mess_size_code(&call_info, &create_xlanguage(Languages::Fortran, 1))?;
        assert_eq!(
            code,
            concat!(
                "MPI_Count message_size = 0;\n",
                "if (*root != MPI_PROC_NULL) {\n",
                "MPI_Fint datatype_size;\n",
                "MPI_Fint ierror_datatype_size;\n",
                "pmpi_type_size_(datatype, &datatype_size, &ierror_datatype_size);\n",
                "message_size =  (MPI_Count) *count * datatype_size;\n",
                "        }"
            )
        );
    }
    Ok(())
}
