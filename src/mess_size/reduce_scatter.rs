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

use super::*;
use crate::config::create_xlanguage;

fn reduce_scatter_call_info(name: &str) -> MpiCallInfo {
    let mut parameters = vec![
        "const void* sendbuf".to_string(),
        "void* recvbuf".to_string(),
        "const int recvcounts[]".to_string(),
        "MPI_Datatype datatype".to_string(),
        "MPI_Op op".to_string(),
        "MPI_Comm comm".to_string(),
    ];
    if name == "Ireduce_scatter" {
        parameters.push("MPI_Request *request".to_string());
    }
    (name.to_string(), parameters)
}

#[test]
fn test_reduce_scatter_c() -> Result<()> {
    for name in ["Reduce_scatter", "Ireduce_scatter"] {
        let call_info = reduce_scatter_call_info(name);
        let code = generate_mess_size_code(&call_info, &create_xlanguage(Languages::C, 0))?;
        assert_eq!(
            code,
            concat!(
                "MPI_Count message_size = 0;\n",
                "int group_size;\n",
                "PMPI_Comm_size(comm, &group_size);\n",
                "int my_rank;\n",
                "PMPI_Comm_rank(comm, &my_rank);\n",
                "int is_intercomm;\n",
                "PMPI_Comm_test_inter(comm, &is_intercomm);\n",
                "if (is_intercomm || group_size > 1) {\n",
                "MPI_Count total_count = 0;\n",
                "for (int i = 0; i < group_size; i++) {\n",
                "total_count += recvcounts[i];\n",
                "}\n",
                "total_count += recvcounts[my_rank];\n",
                "int datatype_size;\n",
                "PMPI_Type_size(datatype, &datatype_size);\n",
                "message_size = (MPI_Count) total_count * datatype_size;\n",
                "}"
            )
        );
    }
    Ok(())
}

#[test]
fn test_reduce_scatter_fortran() -> Result<()> {
    for name in ["Reduce_scatter", "Ireduce_scatter"] {
        let call_info = reduce_scatter_call_info(name);
        let code = generate_mess_size_code(&call_info, &create_xlanguage(Languages::Fortran, 1))?;
        assert_eq!(
            code,
            concat!(
                "MPI_Count message_size = 0;\n",
                "MPI_Fint group_size;\n",
                "MPI_Fint ierror_group_size;\n",
                "pmpi_comm_size_(comm, &group_size, &ierror_group_size);\n",
                "MPI_Fint my_rank;\n",
                "MPI_Fint ierror_my_rank;\n",
                "pmpi_comm_rank_(comm, &my_rank, &ierror_my_rank);\n",
                "MPI_Fint is_intercomm;\n",
                "MPI_Fint ierror_is_intercomm;\n",
                "pmpi_comm_test_inter_(comm, &is_intercomm, &ierror_is_intercomm);\n",
                "if (is_intercomm || group_size > 1) {\n",
                "MPI_Count total_count = 0;\n",
                "for (int i = 0; i < group_size; i++) {\n",
                "total_count += recvcounts[i];\n",
                "}\n",
                "total_count += recvcounts[my_rank];\n",
                "MPI_Fint datatype_size;\n",
                "MPI_Fint ierror_datatype_size;\n",
                "pmpi_type_size_(datatype, &datatype_size, &ierror_datatype_size);\n",
                "message_size = (MPI_Count) total_count * datatype_size;\n",
                "}"
            )
        );
    }
    Ok(())
}
