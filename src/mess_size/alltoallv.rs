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

fn alltoallv_call_info(name: &str) -> MpiCallInfo {
    let mut parameters = vec![
        "const void* sendbuf".to_string(),
        "const int sendcounts[]".to_string(),
        "const int sdispls[]".to_string(),
        "MPI_Datatype sendtype".to_string(),
        "void* recvbuf".to_string(),
        "const int recvcounts[]".to_string(),
        "const int rdispls[]".to_string(),
        "MPI_Datatype recvtype".to_string(),
        "MPI_Comm comm".to_string(),
    ];
    if name == "Ialltoallv" {
        parameters.push("MPI_Request *request".to_string());
    }
    (name.to_string(), parameters)
}

#[test]
fn test_alltoallv_c() -> Result<()> {
    for name in ["Alltoallv", "Ialltoallv"] {
        let call_info = alltoallv_call_info(name);
        let code = generate_mess_size_code(&call_info, &create_xlanguage(Languages::C, 0))?;
        assert_eq!(
            code,
            concat!(
                "int remote_size = 0;\n",
                "int my_rank = 0;\n",
                "int is_intercomm;\n",
                "PMPI_Comm_test_inter(comm, &is_intercomm);\n",
                "if (is_intercomm) {\n",
                "PMPI_Comm_remote_size(comm, &remote_size);\n",
                "// End of inter-communicator code\n",
                "} else {\n",
                "// Intra-communicator code\n",
                "PMPI_Comm_rank(comm, &my_rank);\n",
                "PMPI_Comm_size(comm, &remote_size);\n",
                "remote_size -= 1;\n",
                "}\n",
                "// End of intra-communicator code\n",
                "MPI_Count total_count = 0;\n",
                "for (int i = 0; i < remote_size; i++) {\n",
                "total_count += recvcounts[i];\n",
                "}\n",
                "if (!is_intercomm) {\n",
                "total_count += recvcounts[remote_size];\n",
                "total_count -= recvcounts[my_rank];\n",
                "}\n",
                "int recvtype_size;\n",
                "PMPI_Type_size(recvtype, &recvtype_size);\n",
                "MPI_Count message_size = (MPI_Count) total_count * recvtype_size;\n",
                "if (sendbuf != MPI_IN_PLACE) {\n",
                "MPI_Count total_count = 0;\n",
                "for (int i = 0; i < remote_size; i++) {\n",
                "total_count += sendcounts[i];\n",
                "}\n",
                "if (!is_intercomm) {\n",
                "total_count += sendcounts[remote_size];\n",
                "total_count -= sendcounts[my_rank];\n",
                "}\n",
                "int sendtype_size;\n",
                "PMPI_Type_size(sendtype, &sendtype_size);\n",
                "message_size += (MPI_Count) total_count * sendtype_size;\n",
                "} else {\n",
                "message_size *= 2;\n",
                "}",
            )
        );
    }
    Ok(())
}

#[test]
fn test_alltoallv_fortran() -> Result<()> {
    for name in ["Alltoallv", "Ialltoallv"] {
        let call_info = alltoallv_call_info(name);
        let code = generate_mess_size_code(&call_info, &create_xlanguage(Languages::Fortran, 1))?;
        assert_eq!(
            code,
            concat!(
                "MPI_Fint remote_size = 0;\n",
                "MPI_Fint my_rank = 0;\n",
                "MPI_Fint is_intercomm;\n",
                "MPI_Fint ierror_is_intercomm;\n",
                "pmpi_comm_test_inter_(comm, &is_intercomm, &ierror_is_intercomm);\n",
                "if (is_intercomm) {\n",
                "MPI_Fint ierror_remote_size;\n",
                "pmpi_comm_remote_size_(comm, &remote_size, &ierror_remote_size);\n",
                "// End of inter-communicator code\n",
                "} else {\n",
                "// Intra-communicator code\n",
                "MPI_Fint ierror_my_rank;\n",
                "pmpi_comm_rank_(comm, &my_rank, &ierror_my_rank);\n",
                "MPI_Fint ierror_remote_size;\n",
                "pmpi_comm_size_(comm, &remote_size, &ierror_remote_size);\n",
                "remote_size -= 1;\n",
                "}\n",
                "// End of intra-communicator code\n",
                "MPI_Count total_count = 0;\n",
                "for (int i = 0; i < remote_size; i++) {\n",
                "total_count += recvcounts[i];\n",
                "}\n",
                "if (!is_intercomm) {\n",
                "total_count += recvcounts[remote_size];\n",
                "total_count -= recvcounts[my_rank];\n",
                "}\n",
                "MPI_Fint recvtype_size;\n",
                "MPI_Fint ierror_recvtype_size;\n",
                "pmpi_type_size_(recvtype, &recvtype_size, &ierror_recvtype_size);\n",
                "MPI_Count message_size = (MPI_Count) total_count * recvtype_size;\n",
                "if (sendbuf != MPI_IN_PLACE) {\n",
                "MPI_Count total_count = 0;\n",
                "for (int i = 0; i < remote_size; i++) {\n",
                "total_count += sendcounts[i];\n",
                "}\n",
                "if (!is_intercomm) {\n",
                "total_count += sendcounts[remote_size];\n",
                "total_count -= sendcounts[my_rank];\n",
                "}\n",
                "MPI_Fint sendtype_size;\n",
                "MPI_Fint ierror_sendtype_size;\n",
                "pmpi_type_size_(sendtype, &sendtype_size, &ierror_sendtype_size);\n",
                "message_size += (MPI_Count) total_count * sendtype_size;\n",
                "} else {\n",
                "message_size *= 2;\n",
                "}",
            )
        );
    }
    Ok(())
}
